//! Someone hired to come along, as a save and a neighbouring server are told
//! of them.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most people one player may be said to have along.
const MAX_COMPANY: usize = 16;
/// The bytes one of them takes: their number and their time.
const COMPANION_BYTES: usize = 12;

/// Someone a player has hired, who goes where the player goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptCompanion {
    /// The number they are known by, which says who they are.
    pub id: u64,
    /// How much longer they are paid for, in seconds of play.
    pub left_s: f32,
}

/// Writes whom someone has along.
pub(crate) fn write_company(to: &mut ByteWriter, company: &[KeptCompanion]) {
    let company = &company[..company.len().min(MAX_COMPANY)];
    to.varint(company.len() as u64);
    for companion in company {
        to.u64(companion.id);
        to.f32(companion.left_s);
    }
}

/// Reads whom someone has along: `None` inside when the bytes read but say
/// something that cannot be.
pub(crate) fn read_company(
    from: &mut ByteReader<'_>,
) -> Result<Option<Vec<KeptCompanion>>, WireError> {
    let count = from.count(COMPANION_BYTES)?;
    if count > MAX_COMPANY {
        return Ok(None);
    }
    let mut company = Vec::with_capacity(count);
    for _ in 0..count {
        let companion = KeptCompanion {
            id: from.u64()?,
            left_s: from.f32()?,
        };
        if !companion.left_s.is_finite() || companion.left_s < 0.0 {
            return Ok(None);
        }
        company.push(companion);
    }
    Ok(Some(company))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn company_without_a_time_that_can_be_is_refused() {
        let back = |left_s: f32| {
            let mut w = ByteWriter::new();
            write_company(&mut w, &[KeptCompanion { id: 9, left_s }]);
            read_company(&mut ByteReader::new(&w.into_bytes())).unwrap()
        };
        assert_eq!(
            back(80.0),
            Some(vec![KeptCompanion {
                id: 9,
                left_s: 80.0
            }])
        );
        assert_eq!(back(-1.0), None);
        assert_eq!(back(f32::NAN), None);
    }
}
