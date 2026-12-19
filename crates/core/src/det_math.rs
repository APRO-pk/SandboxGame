//! Platform-independent maths for the simulation.
//!
//! Every function here goes through the pure-Rust `libm` crate, so the result
//! does not depend on the operating system's maths library. The simulation
//! crates are not allowed to call the standard `f64::sin`, `f64::exp` and
//! similar (clippy `disallowed-methods`). Square root, addition and
//! multiplication are correctly rounded by IEEE 754 and may be used directly.

/// Sine of `x` radians.
#[inline]
#[must_use]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Cosine of `x` radians.
#[inline]
#[must_use]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Tangent of `x` radians.
#[inline]
#[must_use]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arcsine, in radians.
#[inline]
#[must_use]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// Arccosine, in radians.
#[inline]
#[must_use]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Arctangent, in radians.
#[inline]
#[must_use]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

/// Four-quadrant arctangent of `y / x`, in radians.
#[inline]
#[must_use]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// e raised to `x`.
#[inline]
#[must_use]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Natural logarithm.
#[inline]
#[must_use]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// Base-10 logarithm.
#[inline]
#[must_use]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// `base` raised to `exponent`.
#[inline]
#[must_use]
pub fn pow(base: f64, exponent: f64) -> f64 {
    libm::pow(base, exponent)
}

/// Cube root.
#[inline]
#[must_use]
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

/// Hyperbolic sine.
#[inline]
#[must_use]
pub fn sinh(x: f64) -> f64 {
    libm::sinh(x)
}

/// Hyperbolic cosine.
#[inline]
#[must_use]
pub fn cosh(x: f64) -> f64 {
    libm::cosh(x)
}

/// Inverse hyperbolic tangent.
#[inline]
#[must_use]
pub fn atanh(x: f64) -> f64 {
    libm::atanh(x)
}

/// Inverse hyperbolic sine.
#[inline]
#[must_use]
pub fn asinh(x: f64) -> f64 {
    libm::asinh(x)
}

/// `sqrt(x*x + y*y)` without undue overflow.
#[inline]
#[must_use]
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bit patterns are pinned so a change of `libm` version that alters a
    /// result shows up as a test failure, not as a silent replay mismatch.
    ///
    /// `exp(1)` is one unit in the last place above the correctly rounded e,
    /// and glibc's `f64::exp` on Linux returns the other neighbour. That is the
    /// platform difference this module exists to remove: every machine now
    /// gets `libm`'s value.
    #[test]
    fn results_are_pinned_to_the_bit() {
        let cases: [(&str, f64, u64); 4] = [
            ("sin(1)", sin(1.0), 0x3FEA_ED54_8F09_0CEE),
            ("cos(1)", cos(1.0), 0x3FE1_4A28_0FB5_068C),
            ("exp(1)", exp(1.0), 0x4005_BF0A_8B14_576A),
            ("ln(10)", ln(10.0), 0x4002_6BB1_BBB5_5516),
        ];
        for (name, got, want) in cases {
            assert_eq!(got.to_bits(), want, "{name} = {got:e}");
        }
    }

    #[test]
    fn identities_hold() {
        let x = 0.7_f64;
        assert!((sin(x) * sin(x) + cos(x) * cos(x) - 1.0).abs() < 1e-15);
        assert!((exp(ln(x)) - x).abs() < 1e-15);
        assert!((pow(2.0, 10.0) - 1024.0).abs() < 1e-12);
        assert!((atan2(1.0, 1.0) - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
    }
}
