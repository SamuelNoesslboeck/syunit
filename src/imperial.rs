use crate::metric::Millimeters;

#[cfg(feature = "serde")]
use serde::{Serialize, Deserialize}; 

// Already defining crate name to use macros like externally
use crate as syunit;

// Distances
    /// Represents metric meters
    #[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
    #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
    pub struct Inches(pub syunit::FloatBase);
    syunit::basic_unit!(Inches, "in");
    syunit::impl_conversion!(Inches, Millimeters, 25.4); 
// 