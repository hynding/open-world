//! Checks for the import port.

use crate::models::sound;
use crate::report::{Report, ensure, ensure_err, must};
use ow_math::SeededRng;
use ow_port_import::{ImportAsk, ImportPort, Imported, SourceError, SourceFiles};
use ow_port_models::ModelLimits;
use std::collections::BTreeMap;

/// How many spoiled copies of a good file an adapter is given.
const SPOILED: u32 = 1_500;
/// How much may come of each: a spoiled file may say that there is a lot.
const LIMITS: ModelLimits = ModelLimits {
    max_vertices: 200_000,
    max_texture_size: 1_024,
    max_textures: 16,
    max_materials: 64,
    max_nodes: 4_096,
    blocks: None,
};

struct Files<'a>(&'a BTreeMap<String, Vec<u8>>);

impl SourceFiles for Files<'_> {
    fn size(&self, name: &str) -> Result<u64, SourceError> {
        let file = self.0.get(name);
        file.map(|bytes| bytes.len() as u64)
            .ok_or_else(|| SourceError::NotThere(name.to_owned()))
    }

    fn read(&self, name: &str, from: u64, most: usize) -> Result<Vec<u8>, SourceError> {
        let file = self.0.get(name);
        let file = file.ok_or_else(|| SourceError::NotThere(name.to_owned()))?;
        let from = usize::try_from(from).unwrap_or(usize::MAX).min(file.len());
        let to = from.saturating_add(most).min(file.len());
        Ok(file.get(from..to).unwrap_or_default().to_vec())
    }
}

fn sound_import(made: &Imported, limits: ModelLimits) -> Result<(), String> {
    sound(&made.model, limits)?;
    ensure(
        made.origin
            .is_none_or(|at| at.latitude_deg.abs() <= 90.0 && at.longitude_deg.abs() <= 360.0),
        || format!("it is at no place on the Earth: {:?}", made.origin),
    )
}

/// Runs the import checks against an adapter, with a good file it reads: its name, and it and
/// those beside it. Every file is spoiled in turn.
pub fn check_import(
    port: &dyn ImportPort,
    name: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> Report {
    let mut report = Report::new("import");
    let ask = ImportAsk {
        limits: LIMITS,
        ..ImportAsk::default()
    };

    report.check("extensions are lower case without a dot", || {
        let formats = port.formats();
        ensure(
            formats.iter().all(|format| {
                let mut endings = format.extensions.iter();
                !format.name.is_empty()
                    && endings.all(|it| !it.contains('.') && *it == it.to_lowercase())
            }),
            || format!("got {formats:?}"),
        )
    });

    report.check("the good file comes out", || {
        let made = must(port.import(&Files(files), name, &ask), "import")?;
        sound_import(&made, ask.limits)?;
        ensure(
            made.model.nodes.iter().any(|it| !it.primitives.is_empty()),
            || "there is nothing in it".to_owned(),
        )
    });

    report.check("what is no such file is refused", || {
        ensure_err(
            port.import(&Files(&BTreeMap::new()), name, &ask),
            "a file that is not there",
        )?;
        for bytes in [&b""[..], b"this is no model", &[0xff; 400]] {
            let bad = BTreeMap::from([(name.to_owned(), bytes.to_vec())]);
            ensure_err(port.import(&Files(&bad), name, &ask), "no such file")?;
        }
        Ok(())
    });

    report.check("limits hold for what comes out", || {
        let tight = ImportAsk {
            limits: ModelLimits {
                max_vertices: 2,
                ..LIMITS
            },
            ..ask
        };
        match port.import(&Files(files), name, &tight) {
            Ok(made) => sound_import(&made, tight.limits),
            Err(_) => Ok(()),
        }
    });

    report.check("spoiled files give an error or something sound", || {
        let mut rng = SeededRng::new(0x696d_706f);
        let names: Vec<&String> = files.keys().collect();
        for _ in 0..SPOILED {
            let mut spoiled = files.clone();
            let Some(file) = spoiled.get_mut(names[rng.index(names.len())]) else {
                continue;
            };
            if file.is_empty() {
                continue;
            }
            for _ in 0..=rng.index(4) {
                let at = rng.index(file.len());
                let digit = b"0123456789,[]{}<>/\"-e."[rng.index(22)];
                let value = if rng.chance(0.5) {
                    digit
                } else {
                    rng.next_u64() as u8
                };
                if let Some(byte) = file.get_mut(at) {
                    *byte = value;
                }
            }
            if rng.chance(0.1) {
                file.truncate(rng.index(file.len()));
            }
            if let Ok(made) = port.import(&Files(&spoiled), name, &ask) {
                sound_import(&made, ask.limits)?;
            }
        }
        Ok(())
    });

    report
}
