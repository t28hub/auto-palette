use crate::next::color::DeltaE;

/// The largest difference at which two colors pass as the same.
///
/// The threshold only has a meaning in its formula, so the two go together.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ColorTolerance {
    /// The formula for the difference between colors.
    delta_e: DeltaE,
    /// The difference at which people stop accepting two colors as the same.
    threshold: f64,
}

impl Default for ColorTolerance {
    /// Creates a tolerance of ΔEOKr2 0.02.
    ///
    /// From ΔE00 1.8, about ΔEOKr2 0.021, of [Paravina et al.](https://doi.org/10.1111/jerd.12149)
    fn default() -> Self {
        Self {
            delta_e: DeltaE::Okr2,
            threshold: 0.02,
        }
    }
}

impl ColorTolerance {
    /// Returns the formula.
    ///
    /// # Returns
    /// The formula for the difference between colors.
    #[inline]
    pub(crate) const fn delta_e(self) -> DeltaE {
        self.delta_e
    }

    /// Returns the threshold.
    ///
    /// # Returns
    /// The difference at which people stop accepting two colors as the same.
    #[inline]
    pub(crate) const fn threshold(self) -> f64 {
        self.threshold
    }
}
