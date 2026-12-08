//! DETERMINISTIC MATHS: the same bits on every computer (BUG-426, 2026-11-28).
//!
//! WHY THIS EXISTS. Rust's `f64::exp`, `ln`, `powf`, `sin`, `cos`, `atan2` and the other
//! transcendental functions are not Rust code: they call the operating system's maths library
//! (Microsoft's C runtime on Windows, glibc on Linux, Apple's libm on a Mac), and those libraries
//! round the last bit differently for some inputs. One last bit is enough: the farming golden
//! (`farming/golden_tests.rs`), recorded on Windows, ended in a different state on Linux x64 and
//! Linux arm64 the first time the release workflow ran the relay's tests on Linux (2026-11-28, run
//! 46221125043). The two Linux machines agreed with each other exactly, which is the signature of the
//! platform library, not of a bug in the farm, and the cause was proved on Windows: the golden run
//! makes 379,068 such calls (exp, ln and a few f32 sin); Microsoft's `ln` is one bit off the
//! correctly rounded answer on 64 of its 28,011 different inputs, and replaying the run with every
//! `ln` answered correctly rounded (as glibc answers) gives the Linux digest exactly. The companion
//! plan (docs/design/companion-play.md, rungs 3a to 5) runs a home's simulation on a Linux host while
//! the player's Windows desktop runs the same systems, and an MMO server's authority needs the same:
//! both sides must compute the same bits.
//!
//! WHAT IT IS. The functions below are the `libm` crate (MIT licence, the Rust project's own port of
//! the FreeBSD and musl maths library, maintained in rust-lang/compiler-builtins): plain Rust compiled
//! into our program, so every target runs the same instructions in the same order and gets the same
//! bits. Its only architecture-specific parts are `sqrt`, `fma` and `rint`, which IEEE 754 requires to
//! be exact, so they cannot differ either. It was already in the build (rapier's maths crates use it),
//! so adopting it downloaded nothing. glam's own transcendental calls (`Quat::from_rotation_y`,
//! `from_axis_angle`, `from_euler`) go through the same crate by glam's `libm` feature (the workspace
//! Cargo.toml), and rapier's through its `enhanced-determinism` feature. Not `Quat::slerp`: glam's
//! SSE2 and NEON back-ends compute its sines with glam's own polynomial, and NEON fuses the
//! multiply-adds, so x86-64 and ARM64 can disagree in the last bit (checked in glam 0.34's source on
//! 2026-12-08; 0.29's SSE2 slerp already used that polynomial). `DQuat::slerp` (scalar f64) does go
//! through libm. None of the shared crates calls slerp today.
//!
//! WHAT IS ALREADY EXACT and needs nothing from here: `+ - * /`, `sqrt`, `mul_add` (one IEEE fused
//! multiply-add), `abs`, `floor`, `ceil`, `round`, `trunc`, `min`, `max`, `clamp`, `rem_euclid`,
//! `to_radians` and `to_degrees` (one multiply each), and `as` casts. Rust never fuses or reorders
//! float operations on its own (no fast-maths), so plain arithmetic is the same on every target.
//!
//! THE RULE (tests/det_math_lint.rs): the crates the server and the desktop both compile
//! (humanity-core, -ship, -terrain, -systems) and the engine's simulation files call these instead of
//! the std methods in all their non-test code, the terrain's meshes included: anything in them can be
//! computed on both sides, and libm's sin and cos cost what the platform's do, so a line drawn inside
//! a crate would buy nothing and leave a list to keep. The renderer, the GUI and the rest of `src/`
//! stay on std (they draw). A single line that must keep std (a glam vector's own `powf`) ends with
//! `// det-math-exempt: <why>`. docs/ai/code-patterns.md has the rule.
//!
//! HOW TO CALL IT. Each function takes an `f32` or an `f64` and returns the same width, named as the
//! std method is: `x.exp()` is `det_math::exp(x)`, `y.atan2(x)` is `det_math::atan2(y, x)`,
//! `x.powf(p)` is `det_math::powf(x, p)`, `a.sin_cos()` is `det_math::sin_cos(a)`. Inside the core
//! it is `crate::det_math`; the ship, terrain and systems crates re-export it, so it is
//! `crate::det_math` there too, and `humanity_core::det_math` in the engine.
//!
//! COST (measured 2026-11-28 on the operator's i7-8700K, release build, ns per call, std then here):
//! sin 13 / 16, cos 15 / 14, atan2 38 / 22, sinf 14 / 10, ln 10 / 15, exp 11 / 18, powf (f64)
//! 42 / 82, powf (f32) 18 / 86. The farm's golden run's own 379,068 calls, replayed in order: 3.6 ms
//! on the platform's library, 5.8 ms here, so about 11 microseconds more per tick against a tick of
//! about 1.4 ms (under 1%); the whole farm timed both ways in one binary, alternately, could not tell
//! them apart (best of 7: 574 ms and 542 ms for 200 ticks on a loaded machine). f32 powf is the one
//! to watch in a hot loop: the planet albedo bake's per-texel colour keeps std for it (drawn only).

mod sealed {
    /// Only f32 and f64 implement [`super::Float`]: the functions here are defined for nothing else.
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// `f32` or `f64`: the two widths every function here takes. Sealed, so nothing else can claim it.
/// The methods are the plumbing behind the free functions; call the functions.
pub trait Float: Copy + sealed::Sealed {
    #[doc(hidden)]
    fn d_exp(self) -> Self;
    #[doc(hidden)]
    fn d_exp2(self) -> Self;
    #[doc(hidden)]
    fn d_exp_m1(self) -> Self;
    #[doc(hidden)]
    fn d_ln(self) -> Self;
    #[doc(hidden)]
    fn d_ln_1p(self) -> Self;
    #[doc(hidden)]
    fn d_log2(self) -> Self;
    #[doc(hidden)]
    fn d_log10(self) -> Self;
    #[doc(hidden)]
    fn d_powf(self, p: Self) -> Self;
    #[doc(hidden)]
    fn d_sin(self) -> Self;
    #[doc(hidden)]
    fn d_cos(self) -> Self;
    #[doc(hidden)]
    fn d_tan(self) -> Self;
    #[doc(hidden)]
    fn d_sin_cos(self) -> (Self, Self);
    #[doc(hidden)]
    fn d_asin(self) -> Self;
    #[doc(hidden)]
    fn d_acos(self) -> Self;
    #[doc(hidden)]
    fn d_atan(self) -> Self;
    #[doc(hidden)]
    fn d_atan2(self, x: Self) -> Self;
    #[doc(hidden)]
    fn d_sinh(self) -> Self;
    #[doc(hidden)]
    fn d_cosh(self) -> Self;
    #[doc(hidden)]
    fn d_tanh(self) -> Self;
    #[doc(hidden)]
    fn d_asinh(self) -> Self;
    #[doc(hidden)]
    fn d_acosh(self) -> Self;
    #[doc(hidden)]
    fn d_atanh(self) -> Self;
    #[doc(hidden)]
    fn d_cbrt(self) -> Self;
    #[doc(hidden)]
    fn d_hypot(self, other: Self) -> Self;
    #[doc(hidden)]
    fn d_one() -> Self;
    #[doc(hidden)]
    fn d_mul(self, other: Self) -> Self;
    #[doc(hidden)]
    fn d_div(self, other: Self) -> Self;
}

/// One width's implementation: every method is the libm function of that width. Written once for
/// both, so the two can never drift apart.
macro_rules! float_impl {
    ($t:ty, $exp:ident, $exp2:ident, $expm1:ident, $log:ident, $log1p:ident, $log2:ident, $log10:ident,
     $pow:ident, $sin:ident, $cos:ident, $tan:ident, $sincos:ident, $asin:ident, $acos:ident, $atan:ident,
     $atan2:ident, $sinh:ident, $cosh:ident, $tanh:ident, $asinh:ident, $acosh:ident, $atanh:ident,
     $cbrt:ident, $hypot:ident) => {
        impl Float for $t {
            #[inline]
            fn d_exp(self) -> Self { libm::$exp(self) }
            #[inline]
            fn d_exp2(self) -> Self { libm::$exp2(self) }
            #[inline]
            fn d_exp_m1(self) -> Self { libm::$expm1(self) }
            #[inline]
            fn d_ln(self) -> Self { libm::$log(self) }
            #[inline]
            fn d_ln_1p(self) -> Self { libm::$log1p(self) }
            #[inline]
            fn d_log2(self) -> Self { libm::$log2(self) }
            #[inline]
            fn d_log10(self) -> Self { libm::$log10(self) }
            #[inline]
            fn d_powf(self, p: Self) -> Self { libm::$pow(self, p) }
            #[inline]
            fn d_sin(self) -> Self { libm::$sin(self) }
            #[inline]
            fn d_cos(self) -> Self { libm::$cos(self) }
            #[inline]
            fn d_tan(self) -> Self { libm::$tan(self) }
            #[inline]
            fn d_sin_cos(self) -> (Self, Self) { libm::$sincos(self) }
            #[inline]
            fn d_asin(self) -> Self { libm::$asin(self) }
            #[inline]
            fn d_acos(self) -> Self { libm::$acos(self) }
            #[inline]
            fn d_atan(self) -> Self { libm::$atan(self) }
            #[inline]
            fn d_atan2(self, x: Self) -> Self { libm::$atan2(self, x) }
            #[inline]
            fn d_sinh(self) -> Self { libm::$sinh(self) }
            #[inline]
            fn d_cosh(self) -> Self { libm::$cosh(self) }
            #[inline]
            fn d_tanh(self) -> Self { libm::$tanh(self) }
            #[inline]
            fn d_asinh(self) -> Self { libm::$asinh(self) }
            #[inline]
            fn d_acosh(self) -> Self { libm::$acosh(self) }
            #[inline]
            fn d_atanh(self) -> Self { libm::$atanh(self) }
            #[inline]
            fn d_cbrt(self) -> Self { libm::$cbrt(self) }
            #[inline]
            fn d_hypot(self, other: Self) -> Self { libm::$hypot(self, other) }
            #[inline]
            fn d_one() -> Self { 1.0 }
            #[inline]
            fn d_mul(self, other: Self) -> Self { self * other }
            #[inline]
            fn d_div(self, other: Self) -> Self { self / other }
        }
    };
}

float_impl!(f64, exp, exp2, expm1, log, log1p, log2, log10, pow, sin, cos, tan, sincos, asin, acos, atan,
    atan2, sinh, cosh, tanh, asinh, acosh, atanh, cbrt, hypot);
float_impl!(f32, expf, exp2f, expm1f, logf, log1pf, log2f, log10f, powf, sinf, cosf, tanf, sincosf, asinf,
    acosf, atanf, atan2f, sinhf, coshf, tanhf, asinhf, acoshf, atanhf, cbrtf, hypotf);

/// e to the power `x` (std's `x.exp()`).
#[inline]
pub fn exp<F: Float>(x: F) -> F { x.d_exp() }
/// 2 to the power `x` (std's `x.exp2()`).
#[inline]
pub fn exp2<F: Float>(x: F) -> F { x.d_exp2() }
/// `exp(x) - 1`, accurate near zero (std's `x.exp_m1()`).
#[inline]
pub fn exp_m1<F: Float>(x: F) -> F { x.d_exp_m1() }
/// The natural logarithm (std's `x.ln()`).
#[inline]
pub fn ln<F: Float>(x: F) -> F { x.d_ln() }
/// `ln(1 + x)`, accurate near zero (std's `x.ln_1p()`).
#[inline]
pub fn ln_1p<F: Float>(x: F) -> F { x.d_ln_1p() }
/// The base-2 logarithm (std's `x.log2()`).
#[inline]
pub fn log2<F: Float>(x: F) -> F { x.d_log2() }
/// The base-10 logarithm (std's `x.log10()`).
#[inline]
pub fn log10<F: Float>(x: F) -> F { x.d_log10() }
/// The logarithm of `x` in `base`, as std's `x.log(base)` defines it: `ln(x) / ln(base)`.
#[inline]
pub fn log<F: Float>(x: F, base: F) -> F { x.d_ln().d_div(base.d_ln()) }
/// `x` to the power `p` (std's `x.powf(p)`).
#[inline]
pub fn powf<F: Float>(x: F, p: F) -> F { x.d_powf(p) }
/// `x` to the integer power `n` (std's `x.powi(n)`), by repeated squaring in exactly the order
/// compiler-rt's `__powidf2` and LLVM's constant expansion use (result starts at 1, multiplied by
/// the running square at each set bit, the reciprocal taken last for a negative `n`). std's `powi`
/// is that already on every target we ship, but Rust leaves its rounding unspecified, so the
/// simulation pins the order here instead of trusting it.
#[inline]
pub fn powi<F: Float>(x: F, n: i32) -> F {
    let mut base = x;
    let mut bits = n.unsigned_abs();
    let mut r = F::d_one();
    loop {
        if bits & 1 != 0 {
            r = r.d_mul(base);
        }
        bits >>= 1;
        if bits == 0 {
            break;
        }
        base = base.d_mul(base);
    }
    if n < 0 { F::d_one().d_div(r) } else { r }
}
/// The sine of `x` radians (std's `x.sin()`).
#[inline]
pub fn sin<F: Float>(x: F) -> F { x.d_sin() }
/// The cosine of `x` radians (std's `x.cos()`).
#[inline]
pub fn cos<F: Float>(x: F) -> F { x.d_cos() }
/// The tangent of `x` radians (std's `x.tan()`).
#[inline]
pub fn tan<F: Float>(x: F) -> F { x.d_tan() }
/// The sine and the cosine of `x` radians at once (std's `x.sin_cos()`).
#[inline]
pub fn sin_cos<F: Float>(x: F) -> (F, F) { x.d_sin_cos() }
/// The arcsine in radians (std's `x.asin()`).
#[inline]
pub fn asin<F: Float>(x: F) -> F { x.d_asin() }
/// The arccosine in radians (std's `x.acos()`).
#[inline]
pub fn acos<F: Float>(x: F) -> F { x.d_acos() }
/// The arctangent in radians (std's `x.atan()`).
#[inline]
pub fn atan<F: Float>(x: F) -> F { x.d_atan() }
/// The angle of the point (`x`, `y`) in radians, `y` first as std's `y.atan2(x)`.
#[inline]
pub fn atan2<F: Float>(y: F, x: F) -> F { y.d_atan2(x) }
/// The hyperbolic sine (std's `x.sinh()`).
#[inline]
pub fn sinh<F: Float>(x: F) -> F { x.d_sinh() }
/// The hyperbolic cosine (std's `x.cosh()`).
#[inline]
pub fn cosh<F: Float>(x: F) -> F { x.d_cosh() }
/// The hyperbolic tangent (std's `x.tanh()`).
#[inline]
pub fn tanh<F: Float>(x: F) -> F { x.d_tanh() }
/// The inverse hyperbolic sine (std's `x.asinh()`).
#[inline]
pub fn asinh<F: Float>(x: F) -> F { x.d_asinh() }
/// The inverse hyperbolic cosine (std's `x.acosh()`).
#[inline]
pub fn acosh<F: Float>(x: F) -> F { x.d_acosh() }
/// The inverse hyperbolic tangent (std's `x.atanh()`).
#[inline]
pub fn atanh<F: Float>(x: F) -> F { x.d_atanh() }
/// The cube root (std's `x.cbrt()`).
#[inline]
pub fn cbrt<F: Float>(x: F) -> F { x.d_cbrt() }
/// `sqrt(x * x + y * y)` without overflow on the way (std's `x.hypot(y)`).
#[inline]
pub fn hypot<F: Float>(x: F, y: F) -> F { x.d_hypot(y) }

#[cfg(test)]
#[path = "det_math_tests.rs"]
mod tests;
