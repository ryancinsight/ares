//! Error-reporting regressions for [`ConstrainedStiffness`] (#128).

use aequitas::systems::si::quantities::{Dimensionless, Force, Length, Pressure};
use ares::{Component, DirichletConditions, NodeIndex, PrescribedDisplacement, SimplexMesh};
use ares_operator::ConstrainedStiffness;
use athena_core::{KrylovBackend, LinearOperator};
use athena_leto::{LetoBackend, LetoBackendError};
use leto::Array1;
use proteus::IsotropicModuli;

fn unit_square_operator<R>(run: impl FnOnce(&ConstrainedStiffness<'_, f64, 2, 3>) -> R) -> R {
    let nodes =
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let cells = [[0, 1, 2], [0, 2, 3]];
    let prescribed = [
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(1), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(1), Length::from_base(0.0)),
    ];
    let mesh = SimplexMesh::try_new(&nodes, &cells).expect("valid mesh");
    let conditions = DirichletConditions::try_new(&prescribed, mesh.node_count()).expect("valid");
    let moduli = IsotropicModuli::from_young_poisson(
        Pressure::from_base(200e9_f64),
        Dimensionless::from_base(0.3_f64),
    )
    .expect("positive-definite moduli");
    let operator = ConstrainedStiffness::new(mesh, moduli, conditions);
    run(&operator)
}

#[test]
fn apply_reports_the_actually_mismatched_buffer_length() {
    unit_square_operator(|operator| {
        let backend = LetoBackend::<f64>::default();
        for (input_len, output_len, expected_right) in
            [(8, 6, 6), (8, 10, 10), (6, 8, 6), (10, 8, 10)]
        {
            let input = Array1::zeros([input_len]);
            let mut output = Array1::zeros([output_len]);
            let err = operator
                .apply(
                    &backend,
                    backend.view(&input),
                    backend.view_mut(&mut output),
                )
                .expect_err("mismatched vector lengths must fail");
            assert!(
                matches!(
                    err,
                    LetoBackendError::LengthMismatch { left: 8, right } if right == expected_right
                ),
                "input={input_len} output={output_len}: got {err:?}, expected right={expected_right}"
            );
        }
    });
}

#[test]
fn load_reports_the_actually_mismatched_buffer_length() {
    unit_square_operator(|operator| {
        for (external_len, rhs_len, expected_right) in
            [(8, 10, 10), (8, 6, 6), (6, 8, 6), (10, 8, 10)]
        {
            let external = vec![Force::from_base(0.0_f64); external_len];
            let mut rhs = vec![Force::from_base(0.0_f64); rhs_len];
            let err = operator
                .load(&external, &mut rhs)
                .expect_err("mismatched load lengths must fail");
            assert!(
                matches!(
                    err,
                    LetoBackendError::LengthMismatch { left: 8, right } if right == expected_right
                ),
                "external={external_len} rhs={rhs_len}: got {err:?}, expected right={expected_right}"
            );
        }
    });
}
