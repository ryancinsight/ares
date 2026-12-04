//! The bound a converged solve puts on the energy identity.

use eunomia::{FloatElement, NumericElement, RealField};

/// Roundings added to `n` when the bound's own evaluation error is stated.
///
/// The longest path to the bound in [`energy_imbalance_bound`] has `n + 10`
/// roundings: the norm's `n` squares and sums, its root and the product by the
/// threshold; the gamma term's three; the quotient by `1 - gamma`; the sum and
/// the final quotient. Counting 16 over-counts it, which is valid because
/// `gamma_k` increases with `k`, and absorbs the gamma term's second-order
/// error.
const EVALUATION_ROUNDINGS: usize = 16;

/// The measured sides of the energy identity and the bound on their gap.
pub struct EnergyImbalance<T> {
    /// `U = (1/2) u . K u`.
    pub strain_energy: T,
    /// `W = (1/2) u . f`.
    pub external_work: T,
    /// The upper bound on `|U - W| / U` implied by the solve's threshold.
    pub bound: T,
}

impl<T: RealField> EnergyImbalance<T> {
    /// The measured `|U - W| / U`.
    #[must_use]
    pub fn relative(&self) -> T {
        (self.strain_energy - self.external_work).abs() / self.strain_energy
    }
}

/// `gamma_k = k u / (1 - k u)` for the unit roundoff `u` of `T`.
fn gamma<T: RealField>(terms: usize) -> T {
    let one = <T as NumericElement>::ONE;
    let terms = <T as FloatElement>::from_count(terms);
    let unit_roundoff = T::EPSILON / (one + one);
    terms * unit_roundoff / (one - terms * unit_roundoff)
}

/// The bound on `|U - W| / U` that the solve's stopping rule implies.
///
/// `internal` is `fl(K u)` from `internal_forces`, `external` the applied load
/// `b` and `threshold` the absolute residual threshold the solve met.
/// `constrained` lists the degrees of freedom held at zero; the function
/// panics if one of them carries a nonzero displacement, since the identity
/// below needs `u_i = 0` there.
///
/// # Derivation
///
/// Take every quantity below as the exact value of the stored floats. On the
/// free rows the residual is `d = b - f` with `f = fl(K u)`, and on the
/// constrained rows `u = 0`, so `u . f - u . b = -u . d` and Cauchy-Schwarz
/// gives `|u . f - u . b| <= |u|_2 |d|_2`.
///
/// Athena accepts a solve when its computed `|fl(b - f)|_2` is at most the
/// threshold `tau` (athena#158, as `residual_floor` states). Each difference
/// carries a relative error of at most `u`, so `|d_i| <= |d^_i| / (1 - u)`.
/// The computed norm of `n` entries squares and sums them with relative error
/// at most `gamma_n` and then takes a root with relative error at most `u`, so
/// `|d^|_2 <= tau / ((1 - u)(1 - gamma_n))`. Since `(1 - u)^2 (1 - gamma_n) >=
/// 1 - gamma_n - 2u >= 1 - gamma_(n+2)`, the product gives
/// `|d|_2 <= tau / (1 - gamma_(n+2))`. The definition of `gamma_k` is
/// Higham, *Accuracy and Stability of Numerical Algorithms*, 2nd ed.,
/// chapter 3, recalled; every inequality above is derived here.
///
/// The measured `S = sum u_i f_i` and `W' = sum u_i b_i` are formed in `T`
/// from `n` products and `n - 1` sums, so each errs by at most `gamma_n` times
/// `sum |u_i f_i|` and `sum |u_i b_i|`. With `U = S / 2` and `W = W' / 2`,
///
/// ```text
/// |U - W| / U <= ( |u|_2 tau / (1 - gamma_(n+2)) + gamma_n (S_abs + W_abs) ) / S
/// ```
///
/// The bound is then divided by `1 - gamma_(n + EVALUATION_ROUNDINGS)`, which
/// covers its own evaluation in `T`.
///
/// # Limits
///
/// `n >= 2`, so a root and a sum exist; `gamma_k` needs `k u < 1`; and the
/// squares and products do not underflow or overflow. The accumulation type is
/// `T`: nothing here widens, so the same body holds at every `RealField`
/// whose roundings are those of `T`. `S` must be positive, which the caller
/// asserts before comparing.
///
/// # Panics
///
/// Panics when the three slices differ in length, when `n < 2`, or when a
/// constrained displacement is nonzero.
pub fn energy_imbalance_bound<T: RealField>(
    displacement: &[T],
    internal: &[T],
    external: &[T],
    threshold: T,
    constrained: &[usize],
) -> EnergyImbalance<T> {
    let zero = <T as NumericElement>::ZERO;
    let n = displacement.len();
    assert!(n >= 2, "the bound needs a sum and a root, so n >= 2");
    assert!(
        internal.len() == n && external.len() == n,
        "displacement, internal forces and load differ in length"
    );
    for dof in constrained {
        assert!(
            displacement[*dof].abs() <= zero,
            "constrained displacement {dof} is nonzero, so u . d has a reaction term"
        );
    }

    let (mut strain, mut strain_abs) = (zero, zero);
    let (mut work, mut work_abs) = (zero, zero);
    let mut squares = zero;
    for ((u, f), b) in displacement.iter().zip(internal).zip(external) {
        let (internal_term, external_term) = (*u * *f, *u * *b);
        strain += internal_term;
        strain_abs += internal_term.abs();
        work += external_term;
        work_abs += external_term.abs();
        squares += *u * *u;
    }

    let one = <T as NumericElement>::ONE;
    let solver = squares.sqrt() * threshold / (one - gamma::<T>(n + 2));
    let dot_products = gamma::<T>(n) * (strain_abs + work_abs);
    let bound = (solver + dot_products) / strain / (one - gamma::<T>(n + EVALUATION_ROUNDINGS));

    let two = one + one;
    EnergyImbalance {
        strain_energy: strain / two,
        external_work: work / two,
        bound,
    }
}

/// The unit roundoff `2^-24` of `f32`.
fn f32_unit_roundoff() -> f64 {
    f64::from(f32::EPSILON) / 2.0
}

/// Roundings that separate the bound at `f32` from its value in `f64`.
///
/// On the hand-evaluated inputs every sum is an integer under `2^24` and the
/// norm is exactly 32, so only the gamma quotients, the differences from one, the sum
/// and the final quotient round: at most six on any path. The `f64` reference
/// adds one smaller by `2^29`, so seven unit roundoffs bound the difference.
const F32_PATH_ROUNDINGS: f64 = 7.0;

fn gamma_f64(terms: f64) -> f64 {
    terms * f32_unit_roundoff() / (1.0 - terms * f32_unit_roundoff())
}

/// 1024 entries, `high` on the first 768 and `low` on the rest.
fn split(high: f32, low: f32) -> Vec<f32> {
    (0..1024)
        .map(|i| if i < 768 { high } else { low })
        .collect()
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "the energies are sums of integers below 2^24 halved, exact in f32."
)]
fn the_bound_follows_the_hand_evaluated_expression() {
    // u = 1 so |u| = 32; f = 3 then -1 (S = 2048, S_abs = 2560); b = 5 then
    // -3 (W' = 3072, W_abs = 4608). Mixed signs separate S_abs from S.
    let (displacement, internal, external) = (vec![1.0; 1024], split(3.0, -1.0), split(5.0, -3.0));
    let imbalance = energy_imbalance_bound(&displacement, &internal, &external, 0.5_f32, &[]);

    assert_eq!(imbalance.strain_energy, 1024.0);
    assert_eq!(imbalance.external_work, 1536.0);
    // |u| tau = 16 over 1 - gamma_1026, plus gamma_1024 (2560 + 4608), over
    // S = 2048 and the margin 1 - gamma_1040.
    let expected = (16.0 / (1.0 - gamma_f64(1026.0)) + 7168.0 * gamma_f64(1024.0))
        / 2048.0
        / (1.0 - gamma_f64(1040.0));
    let difference = (f64::from(imbalance.bound) - expected).abs() / expected;
    assert!(
        difference <= F32_PATH_ROUNDINGS * f32_unit_roundoff(),
        "the bound {} differs from the hand value {expected} by {difference:.3e} relative",
        imbalance.bound
    );
}

#[test]
#[should_panic(expected = "constrained displacement 1 is nonzero")]
fn a_moved_constrained_dof_is_refused() {
    let _ = energy_imbalance_bound(&[0.0_f64, 1.0], &[1.0, 1.0], &[1.0, 1.0], 0.5, &[1]);
}
