//! The constrained stiffness as an Athena [`LinearOperator`].
use aequitas::systems::si::quantities::{Force, Length};
use ares::{DirichletConditions, MisshapedField, SimplexMesh};
use athena_core::LinearOperator;
use athena_leto::{LetoBackend, LetoBackendError};
use eunomia::{NumericElement, RealField};
use leto::{ArrayView1, ArrayViewMut1};
use leto_ops::RealScalar;
use mnemosyne::RegionSlice;
use proteus::IsotropicModuli;

/// The Dirichlet-constrained stiffness of one mesh, as an Athena operator.
///
/// Borrows the mesh, conditions, and material; owns only the scratch buffer
/// the constrained action needs. A Krylov solve applies this once per
/// iteration, so the buffer is allocated at construction and reused — the
/// domain crate refuses to allocate, and this is the layer that is allowed to.
///
/// # Interior mutability, and why it is here rather than in `ares`
///
/// `LinearOperator::apply` takes `&self`, because a solver holds the operator
/// immutably while iterating. The scratch buffer must nonetheless be written
/// on every application, so it lives behind a [`RefCell`](core::cell::RefCell)
/// — the one place in this stack where that is the right answer, precisely
/// because it is confined to a buffer no caller can observe. `ares` keeps the
/// scratch as an explicit parameter, so the domain crate stays free of
/// interior mutability and a caller with a `&mut` buffer never pays for a
/// borrow flag.
pub struct ConstrainedStiffness<'system, T, const D: usize, const N: usize> {
    mesh: SimplexMesh<'system, T, D, N>,
    moduli: IsotropicModuli<T>,
    conditions: DirichletConditions<'system, T, D>,
    pub(super) input: core::cell::RefCell<RegionSlice<Length<T>>>,
    scratch: core::cell::RefCell<RegionSlice<Length<T>>>,
    pub(super) image: core::cell::RefCell<RegionSlice<Force<T>>>,
}

impl<'system, T: RealField, const D: usize, const N: usize> ConstrainedStiffness<'system, T, D, N> {
    /// Build the operator for a mesh, material, and condition set.
    ///
    /// Allocates the scratch buffer once. `DirichletConditions::try_new`
    /// checks conditions against a bare node count rather than binding them to
    /// `mesh` (deferred to the next major version for `SemVer` compatibility;
    /// see #125), so [`load`](Self::load) and [`LinearOperator::apply`] reject
    /// out-of-range conditions at runtime rather than silently dropping them.
    #[must_use]
    pub fn new(
        mesh: SimplexMesh<'system, T, D, N>,
        moduli: IsotropicModuli<T>,
        conditions: DirichletConditions<'system, T, D>,
    ) -> Self {
        let dofs = mesh.degrees_of_freedom();
        let zero_length = Length::from_base(<T as NumericElement>::ZERO);
        let zero_force = Force::from_base(<T as NumericElement>::ZERO);
        Self {
            mesh,
            moduli,
            conditions,
            input: core::cell::RefCell::new(RegionSlice::from_fn(dofs, |_| zero_length)),
            scratch: core::cell::RefCell::new(RegionSlice::from_fn(dofs, |_| zero_length)),
            image: core::cell::RefCell::new(RegionSlice::from_fn(dofs, |_| zero_force)),
        }
    }

    /// The mesh this operator acts on.
    #[must_use]
    pub const fn mesh(&self) -> &SimplexMesh<'system, T, D, N> {
        &self.mesh
    }

    /// The conditions constraining it.
    #[must_use]
    pub const fn conditions(&self) -> &DirichletConditions<'system, T, D> {
        &self.conditions
    }

    /// The material closing it.
    #[must_use]
    pub const fn moduli(&self) -> &IsotropicModuli<T> {
        &self.moduli
    }

    /// Build the right-hand side for an applied load.
    ///
    /// Wraps [`SimplexMesh::constrained_load`] with this operator's scratch, so
    /// the load and the operator cannot disagree about the conditions they
    /// were built from.
    ///
    /// # Errors
    ///
    /// Returns [`LetoBackendError::LengthMismatch`] when the load lengths do
    /// not match the mesh or a Dirichlet condition names a node outside the
    /// mesh.
    pub fn load(
        &self,
        external: &[Force<T>],
        right_hand_side: &mut [Force<T>],
    ) -> Result<(), LetoBackendError> {
        let mut scratch = self.scratch.borrow_mut();
        self.mesh
            .constrained_load(
                &self.moduli,
                &self.conditions,
                external,
                right_hand_side,
                &mut scratch,
            )
            .map_err(|error| misshaped_to_leto(error, self.mesh.degrees_of_freedom()))
    }
}

fn misshaped_to_leto(error: MisshapedField, expected_dofs: usize) -> LetoBackendError {
    match error {
        MisshapedField::Displacement { expected, found }
        | MisshapedField::Force { expected, found }
        | MisshapedField::Load { expected, found }
        | MisshapedField::Scratch { expected, found } => LetoBackendError::LengthMismatch {
            left: expected,
            right: found,
        },
        MisshapedField::ConditionOutOfRange { node, nodes } => LetoBackendError::LengthMismatch {
            left: nodes,
            right: node.saturating_add(1),
        },
        // Unreachable for current `MisshapedField` variants; kept panic-free for
        // `#[non_exhaustive]` forward compatibility.
        _ => LetoBackendError::LengthMismatch {
            left: expected_dofs,
            right: 0,
        },
    }
}

impl<T: RealScalar + RealField, const D: usize, const N: usize> LinearOperator<LetoBackend<T>>
    for ConstrainedStiffness<'_, T, D, N>
{
    fn dimension(&self) -> usize {
        self.mesh.degrees_of_freedom()
    }

    fn apply(
        &self,
        _backend: &LetoBackend<T>,
        input: ArrayView1<'_, T>,
        mut output: ArrayViewMut1<'_, T>,
    ) -> Result<(), LetoBackendError> {
        // Athena's host vectors are contiguous by construction, but a strided
        // view is representable, and assembly indexes by degree of freedom. A
        // silent stride would read the wrong entries rather than fail.
        let input = input
            .as_slice()
            .ok_or(LetoBackendError::NonContiguousVector)?;
        let output = output
            .as_mut_slice()
            .ok_or(LetoBackendError::NonContiguousVector)?;
        // Athena's vector is a raw host buffer. Aequitas 0.11 has no safe
        // by-reference cast from `&[T]` to `&[Length<T>]`, and this crate
        // forbids unsafe, so the typed assembly borrows these reused buffers.
        // The copy is the seam; the element kernel still gathers base values
        // once per cell.
        let expected = self.mesh.degrees_of_freedom();
        if input.len() != expected {
            return Err(LetoBackendError::LengthMismatch {
                left: expected,
                right: input.len(),
            });
        }
        if output.len() != expected {
            return Err(LetoBackendError::LengthMismatch {
                left: expected,
                right: output.len(),
            });
        }
        {
            let mut displacement = self.input.borrow_mut();
            for (slot, value) in displacement.iter_mut().zip(input.iter()) {
                *slot = Length::from_base(*value);
            }
        }
        let displacement = self.input.borrow();
        let mut scratch = self.scratch.borrow_mut();
        let mut image = self.image.borrow_mut();
        self.mesh
            .constrained_action(
                &self.moduli,
                &self.conditions,
                &displacement,
                &mut image,
                &mut scratch,
            )
            .map_err(|error| misshaped_to_leto(error, expected))?;
        for (slot, value) in output.iter_mut().zip(image.iter()) {
            *slot = value.into_base();
        }
        Ok(())
    }
}
