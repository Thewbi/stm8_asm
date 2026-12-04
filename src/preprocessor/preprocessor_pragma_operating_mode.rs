use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PreprocessorPragmaOperatingMode {

    // normal operation, no preprocessor instruction
    Normal,

    // pack
    Pack
}

impl fmt::Display for PreprocessorPragmaOperatingMode {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            PreprocessorPragmaOperatingMode::Normal => { write!(f, "Normal").expect("Write failed!"); }
            PreprocessorPragmaOperatingMode::Pack => { write!(f, "Pack").expect("Write failed!"); }
        }

        Ok(())
    }
}