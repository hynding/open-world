//! What is told of a thing.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most lines of each sort that are told of one thing.
const MOST_LINES: usize = 64;

/// One thing that is so, such as how full a tank is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fact {
    /// What it is about, in a word or two.
    pub name: String,
    /// What is so, with its unit.
    pub value: String,
}

/// Something that may be changed about a thing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Change {
    /// What it does, in a few words.
    pub words: String,
    /// The line of the console that does it.
    pub line: String,
}

/// What is told of one thing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Readout {
    /// What it is.
    pub title: String,
    /// What it is doing now.
    pub doing: String,
    /// Why it does that, the most important reason first.
    pub why: Vec<String>,
    /// What else is so, the most important first.
    pub facts: Vec<Fact>,
    /// What whoever asked may change about it. None for somebody who may change nothing.
    pub changes: Vec<Change>,
}

impl Readout {
    /// Tells of a thing with this name that is doing this.
    pub fn of(title: impl Into<String>, doing: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            doing: doing.into(),
            ..Self::default()
        }
    }

    /// Adds a reason for what it does.
    pub fn because(&mut self, why: impl Into<String>) {
        self.why.push(why.into());
    }

    /// Adds something that is so.
    pub fn fact(&mut self, name: &str, value: impl Into<String>) {
        self.facts.push(Fact {
            name: name.to_owned(),
            value: value.into(),
        });
    }

    /// Adds something that may be changed.
    pub fn change(&mut self, words: &str, line: &str) {
        self.changes.push(Change {
            words: words.to_owned(),
            line: line.to_owned(),
        });
    }

    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.string(&self.title);
        w.string(&self.doing);
        w.varint(self.why.len().min(MOST_LINES) as u64);
        for why in self.why.iter().take(MOST_LINES) {
            w.string(why);
        }
        let mut pairs = |pairs: Vec<(&str, &str)>| {
            w.varint(pairs.len().min(MOST_LINES) as u64);
            for (one, other) in pairs.into_iter().take(MOST_LINES) {
                w.string(one);
                w.string(other);
            }
        };
        let facts = self.facts.iter();
        pairs(facts.map(|it| (&*it.name, &*it.value)).collect());
        let changes = self.changes.iter();
        pairs(changes.map(|it| (&*it.words, &*it.line)).collect());
    }

    /// Reads what [`Self::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        fn count(r: &mut ByteReader<'_>, each: usize) -> Result<usize, WireError> {
            let count = r.count(each)?;
            if count > MOST_LINES {
                return Err(WireError::BlockTooLarge(count as u64));
            }
            Ok(count)
        }
        let mut readout = Self::of(r.string()?, r.string()?);
        for _ in 0..count(r, 1)? {
            readout.why.push(r.string()?.to_owned());
        }
        for _ in 0..count(r, 2)? {
            readout.fact(r.string()?, r.string()?);
        }
        for _ in 0..count(r, 2)? {
            readout.change(r.string()?, r.string()?);
        }
        Ok(readout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_readout_comes_back_and_half_of_one_does_not() {
        let mut readout = Readout::of("a bus", "stands");
        readout.because("people are getting on");
        readout.fact("speed", "0 km/h");
        readout.change("Have it drive on", "on");
        let mut w = ByteWriter::new();
        readout.write(&mut w);
        let bytes = w.into_bytes();
        assert_eq!(Readout::read(&mut ByteReader::new(&bytes)), Ok(readout));
        for end in 0..bytes.len() {
            assert!(Readout::read(&mut ByteReader::new(&bytes[..end])).is_err());
        }
    }

    #[test]
    fn no_more_is_told_than_is_read() {
        let mut readout = Readout::of("a wall", "stands");
        for _ in 0..MOST_LINES * 2 {
            readout.because("it was built");
        }
        let mut w = ByteWriter::new();
        readout.write(&mut w);
        let bytes = w.into_bytes();
        let back = Readout::read(&mut ByteReader::new(&bytes)).unwrap();
        assert_eq!(back.why.len(), MOST_LINES);
    }
}
