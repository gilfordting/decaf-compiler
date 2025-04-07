#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Immediate {
    pub value: i32, // immediates are limited to 32-bit signed values
                    // TODO: handle long immediates?
}
