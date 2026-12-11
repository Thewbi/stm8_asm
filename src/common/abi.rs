#[derive(Clone, Debug, PartialEq)]
pub enum ABI {
    SystemV,
    WINAPI, // why does it matter? read md\WIN32_API_MASM_Programming.md
}

pub const WINABI_API_SHADOW_SPACE_SIZE_IN_BYTES: usize = 32;