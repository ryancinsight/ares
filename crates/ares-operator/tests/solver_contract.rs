//! Exercise the real Ares operator at the Athena direct-solve boundary.
use aequitas::systems::si::quantities::{Dimensionless, ElasticModulus, Force, Length};
use ares::{Component, DirichletConditions, NodeIndex, PrescribedDisplacement, SimplexMesh};
use ares_operator::ConstrainedStiffness;
use athena_core::{AbsoluteTolerance, ConvergencePolicy, LinearOperator, RelativeTolerance};
use athena_leto::{LetoBackend, LetoBackendError, LinearSolverChain, LinearSolverState};
use leto::{Array1, LetoError};
use leto_ops::application::sparse::{CooMatrix, CsrMatrix};
use proteus::{IsotropicModuli, PoissonsRatio, YoungsModulus};

fn chain() -> LinearSolverChain<f64> {
    LinearSolverChain::new(
        ConvergencePolicy::new(
            AbsoluteTolerance::from_residual_units(0.),
            RelativeTolerance::from_ratio(1e-12),
            32,
        )
        .expect("policy"),
    )
}

fn assert_refusal(matrix: &CsrMatrix<f64>, rhs: &Array1<f64>) {
    let n = matrix.nrows();
    let mut state = LinearSolverState::default();
    for result in [
        chain().solve_direct(matrix, rhs),
        chain().solve(matrix, rhs, n),
        chain().solve_with_guess_state(matrix, rhs, n, Some(rhs), &mut state),
    ] {
        assert!(
            matches!(
                result,
                Err(LetoBackendError::Leto(LetoError::SingularMatrix { .. }))
            ),
            "{result:?}"
        );
    }
}

#[test]
fn unheld_conduction_refuses_both_loads() {
    // Independent scalar fixture. Ares itself supplies a mechanics operator.
    let mut heat = CooMatrix::new(3, 3);
    for (i, row) in [[1., -1., 0.], [-1., 2., -1.], [0., -1., 1.]]
        .into_iter()
        .enumerate()
    {
        for (j, v) in row.into_iter().enumerate() {
            heat.push(i, j, v);
        }
    }
    for load in [0., 1.] {
        assert_refusal(
            &heat.to_csr(),
            &Array1::from_shape_vec([3], vec![load; 3]).expect("shape"),
        );
    }
}

#[test]
fn pinning_one_corner_leaves_a_rigid_rotation() {
    let zero = Length::from_base(0.);
    let unit = Length::from_base(1.);
    let nodes = [[zero, zero], [unit, zero], [zero, unit]];
    let cells = [[0, 1, 2]];
    let holds = [(0, 0), (0, 1), (1, 1)].map(|(node, axis)| {
        PrescribedDisplacement::new(NodeIndex::new(node), Component::new(axis), zero)
    });
    for count in [2, 3] {
        let mesh = SimplexMesh::try_new(&nodes, &cells).expect("unit triangle");
        let conditions = DirichletConditions::try_new(&holds[..count], 3).expect("holds");
        let moduli = IsotropicModuli::from_young_poisson(
            YoungsModulus::new(ElasticModulus::from_base(2.)).expect("E"),
            PoissonsRatio::new(Dimensionless::from_base(0.)).expect("nu"),
        )
        .expect("material");
        let op = ConstrainedStiffness::new(mesh, moduli, conditions);
        // Probing basis columns is confined to this six-DOF integration test.
        let backend = LetoBackend::<f64>::default();
        let mut stiffness = CooMatrix::new(6, 6);
        let mut image = Array1::zeros([6]);
        let mut input = Array1::zeros([6]);
        for j in 0..6 {
            input[j] = 1.;
            op.apply(&backend, input.view(), image.view_mut())
                .expect("apply");
            for i in 0..6 {
                stiffness.push(i, j, image[i]);
            }
            input[j] = 0.;
        }
        let matrix = stiffness.to_csr();
        // Rotation about the origin, u=(-y,x). The third hold removes it.
        input[3] = 1.;
        input[4] = -1.;
        op.apply(&backend, input.view(), image.view_mut())
            .expect("rotate");
        assert_eq!(image.iter().all(|v| v.abs() < f64::EPSILON), count == 2);
        for force in [0., 1.] {
            let mut external = [Force::from_base(0.); 6];
            external[4] = Force::from_base(force);
            let mut load = [Force::from_base(0.); 6];
            op.load(&external, &mut load).expect("load");
            let rhs = Array1::from_shape_vec([6], load.into_iter().map(Force::into_base).collect())
                .expect("shape");
            if count == 2 {
                assert_refusal(&matrix, &rhs);
            } else {
                // With mu=1 and area=1/2 the free shear stiffness is 1/2.
                let x = chain()
                    .solve_direct(&matrix, &rhs)
                    .expect("stable triangle");
                assert!((x[4] - 2. * force).abs() < 1e-13);
                op.apply(&backend, x.view(), image.view_mut())
                    .expect("residual");
                assert!(
                    image
                        .iter()
                        .zip(rhs.iter())
                        .all(|(a, b)| (a - b).abs() < 1e-13)
                );
            }
        }
    }
}
