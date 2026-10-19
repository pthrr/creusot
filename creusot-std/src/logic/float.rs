//! Logical IEEE 754 floating-point numbers, as seen by Why3 and SMT solvers.
//! In particular, the types in this file have only one NaN value.
use crate::{
    logic::{
        ops::{AddLogic, DivLogic, MulLogic, NegLogic, SubLogic},
        real::Real,
    },
    prelude::*,
};

macro_rules! logic_float {
    (
        $logic:ident, $float:ty, $m:literal, $from:ident, $to:ident,
        $doc:literal
    ) => {
        #[doc = concat!("The IEEE 754 ", $doc, " floats of Why3, where all the NaNs are merged.")]
        ///
        #[doc = concat!("Unlike [`", stringify!($float), "`], which has all the bit patterns of ",
            "the format (so that NaNs keep their sign and payload), this type has a single NaN: ",
            "two NaNs of this type are always equal. Use [`Self::", stringify!($from), "`] and ",
            "[`Self::", stringify!($to), "`] to convert between the two types.")]
        ///
        /// The arithmetic operations (`+`, `-`, `*`, `/`) round to nearest, ties to even.
        /// The comparisons of IEEE 754 are [`Self::ieee_eq`], [`Self::ieee_lt`] and
        /// [`Self::ieee_le`]. The order given by [`PartialOrdLogic`] is _not_ that of IEEE 754:
        /// `<=` is reflexive, also on NaN, and distinguishes `+0` and `-0`.
        #[builtin(concat!("creusot.float.", $m, "Logic.t"))]
        pub struct $logic;

        impl $logic {
            #[doc = concat!("The value of a [`", stringify!($float), "`], all NaNs being merged.")]
            #[logic]
            #[builtin(concat!("creusot.float.", $m, ".to_logic"))]
            pub fn $from(_: $float) -> Self {
                dead
            }

            #[doc = concat!("A [`", stringify!($float), "`] with this value.")]
            ///
            /// If this value is not a NaN, there is a single such float. Otherwise, the bits of
            /// the resulting NaN are unspecified.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, ".from_logic"))]
            pub fn $to(self) -> $float {
                dead
            }

            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.is_nan"))]
            pub fn is_nan(self) -> bool {
                dead
            }

            /// Is this value neither infinite nor a NaN?
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.t'isFinite"))]
            pub fn is_finite(self) -> bool {
                dead
            }

            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.is_infinite"))]
            pub fn is_infinite(self) -> bool {
                dead
            }

            /// Equality of IEEE 754: NaN is not equal to itself, and `+0` is equal to `-0`.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.eq"))]
            pub fn ieee_eq(self, _: Self) -> bool {
                dead
            }

            /// `<` of IEEE 754: false if one of the operands is a NaN.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.lt"))]
            pub fn ieee_lt(self, _: Self) -> bool {
                dead
            }

            /// `<=` of IEEE 754: false if one of the operands is a NaN.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.le"))]
            pub fn ieee_le(self, _: Self) -> bool {
                dead
            }

            /// The real number this value denotes. Unconstrained on infinities and NaN, so every
            /// use states [`Self::is_finite`] alongside it.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.t'real"))]
            pub fn to_real(self) -> Real {
                dead
            }

            /// Zero, of either sign.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.is_zero"))]
            pub fn is_zero(self) -> bool {
                dead
            }

            /// IEEE absolute value. Exact: clears the sign.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.abs"))]
            pub fn abs(self) -> Self {
                dead
            }

            /// IEEE square root, correctly rounded to nearest-even.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.sqrt (", $m, "Logic.RNE)"))]
            pub fn sqrt(self) -> Self {
                dead
            }

            /// Rounding to an integral value, ties to even. Exact.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.roundToIntegral (", $m, "Logic.RNE)"))]
            pub fn round_ties_even(self) -> Self {
                dead
            }

            /// IEEE fused multiply-add: `self · a + b`, rounded once to nearest-even.
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.fma (", $m, "Logic.RNE)"))]
            pub fn mul_add(self, _: Self, _: Self) -> Self {
                dead
            }

            /// Scaling by a power of two is exact while the result stays in range: only the
            /// exponent changes, also for a subnormal `x`. Bounded by `2^64`, below both formats'
            /// `MAX` and the largest power of two the solvers know as a number (`bv.Pow2int`). An
            /// IEEE 754 fact the solvers do not derive, so it is assumed.
            ///
            /// A ghost function rather than a lemma: a call instantiates the contract at its
            /// arguments, whereas the solvers never instantiate a lemma about float arithmetic,
            /// having no uninterpreted symbol to trigger on. Stated with `2^k` rather than the
            /// real of `scale`, because a product of two float reals stalls the solvers even
            /// where it follows by substitution.
            #[trusted]
            #[check(ghost)]
            #[requires(Self::$from(x).is_finite() && Self::$from(scale).is_finite())]
            #[requires(0 <= *k && Self::$from(scale).to_real() == Real::from_int(Int::pow2(*k)))]
            #[requires(Real::from_int(-Int::pow2(64))
                <= Self::$from(x).to_real() * Real::from_int(Int::pow2(*k)))]
            #[requires(Self::$from(x).to_real() * Real::from_int(Int::pow2(*k))
                <= Real::from_int(Int::pow2(64)))]
            #[ensures((Self::$from(x) * Self::$from(scale)).is_finite())]
            #[ensures((Self::$from(x) * Self::$from(scale)).to_real()
                == Self::$from(x).to_real() * Real::from_int(Int::pow2(*k)))]
            pub fn exact_scaling(x: $float, scale: $float, k: Snapshot<Int>) {
                let _ = (x, scale, k);
            }
        }

        impl AddLogic for $logic {
            type Output = Self;
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.add (", $m, "Logic.RNE)"))]
            fn add_logic(self, _: Self) -> Self {
                dead
            }
        }

        impl SubLogic for $logic {
            type Output = Self;
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.sub (", $m, "Logic.RNE)"))]
            fn sub_logic(self, _: Self) -> Self {
                dead
            }
        }

        impl MulLogic for $logic {
            type Output = Self;
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.mul (", $m, "Logic.RNE)"))]
            fn mul_logic(self, _: Self) -> Self {
                dead
            }
        }

        impl DivLogic for $logic {
            type Output = Self;
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.div (", $m, "Logic.RNE)"))]
            fn div_logic(self, _: Self) -> Self {
                dead
            }
        }

        impl NegLogic for $logic {
            type Output = Self;
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.neg"))]
            fn neg_logic(self) -> Self {
                dead
            }
        }

        #[doc = concat!("The logical partial order on [`", stringify!($logic), "`] is defined so that `<` exactly")]
        /// matches the IEEE 754 definition. However, a consequence of the peculiarities of
        /// IEEE 754 is that `<=` is **not** the same as in IEEE 754. In particular, it is
        /// reflexive, even on NaN (while IEEE 754 defines `NaN <= NaN` as false), and it makes
        /// `+0` and `-0` incomparable: `+0 <= -0` and `-0 <= +0` are both false, while IEEE 754
        /// defines both as true.
        impl PartialOrdLogic for $logic {
            #[logic]
            #[builtin(concat!("creusot.float.", $m, "Logic.lt"))]
            fn lt_log(self, _: Self) -> bool {
                dead
            }

            #[logic]
            fn irreflexive(self) {}

            #[logic]
            fn transitive(x: Self, y: Self, z: Self) {}

            #[logic]
            fn le_lt_log(self, other: Self) {}
        }
    };
}

logic_float!(F32Logic, f32, "Float32", from_f32, to_f32, "binary32");
logic_float!(F64Logic, f64, "Float64", from_f64, to_f64, "binary64");

/// `x` is finite and `x as f32` rounds to a finite `f32`: the precondition the
/// program-level `f64 as f32` cast asserts. Stated through the prelude's own
/// predicate, so a caller that establishes it discharges the cast's guard
/// syntactically instead of making the provers relate a hand-written bound
/// on `f32::MAX` to IEEE rounding.
#[logic]
#[builtin("creusot.float.FloatConvert.narrowing_in_range")]
pub fn narrows_to_f32(_x: f64) -> bool {
    dead
}
