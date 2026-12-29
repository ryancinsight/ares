//! Single-source-of-truth mesh and interface invariants for [`StructuralPartition`] (#126).

use aequitas::systems::si::quantities::{Dimensionless, ElasticModulus, Length};
use ares::{Component, DirichletConditions, NodeIndex, PrescribedDisplacement, SimplexMesh};
use ares_coupling::{InvalidInterface, PartitionError, StructuralInterface, StructuralPartition};
use ares_operator::ConstrainedStiffness;
use athena_core::{AbsoluteTolerance, ConvergencePolicy, RelativeTolerance};
use proteus::{IsotropicModuli, PoissonsRatio, YoungsModulus};

fn moduli() -> IsotropicModuli<f64> {
    IsotropicModuli::from_young_poisson(
        YoungsModulus::new(ElasticModulus::from_base(200e9_f64)).expect("valid Young's modulus"),
        PoissonsRatio::new(Dimensionless::from_base(0.3_f64)).expect("valid Poisson's ratio"),
    )
    .expect("positive-definite moduli")
}

#[test]
fn try_new_rejects_mismatched_mesh_and_mismatched_interface() {
    let unit =
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let stretched =
        [[0.0, 0.0], [3.0, 0.0], [3.0, 1.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let cells = [[0, 1, 2], [0, 2, 3]];
    let clamped = [
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(1), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(1), Length::from_base(0.0)),
    ];
    let unit_mesh = SimplexMesh::try_new(&unit, &cells).expect("valid unit mesh");
    let big_mesh = SimplexMesh::try_new(&stretched, &cells).expect("valid stretched mesh");
    let conditions = DirichletConditions::try_new(&clamped, unit_mesh.node_count()).expect("valid");
    let interface = StructuralInterface::try_new(&[1, 2], &[[1, 2]], &unit_mesh).expect("valid");
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(1e-12),
        RelativeTolerance::from_ratio(0.0),
        100,
    )
    .expect("valid policy");

    let mismatch = StructuralPartition::try_new(
        big_mesh,
        ConstrainedStiffness::new(unit_mesh, moduli(), conditions),
        interface,
        policy,
    );
    assert!(matches!(mismatch, Err(PartitionError::MeshMismatch)));

    // Equal-value distinct backing slices are accepted and use operator.mesh().
    let unit_clone = unit;
    let clone_mesh = SimplexMesh::try_new(&unit_clone, &cells).expect("valid cloned mesh");
    let ok = StructuralPartition::try_new(
        clone_mesh,
        ConstrainedStiffness::new(unit_mesh, moduli(), conditions),
        interface,
        policy,
    )
    .expect("identical geometry must be accepted");
    assert!(core::ptr::eq(ok.mesh().nodes(), unit_mesh.nodes()));

    // An interface validated on a larger mesh is rejected against operator.mesh().
    let five_nodes = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [2.0, 0.5]]
        .map(|point| point.map(Length::from_base));
    let five_mesh = SimplexMesh::try_new(&five_nodes, &[[0, 1, 2], [0, 2, 3], [1, 4, 2]])
        .expect("valid 5-node mesh");
    let five_interface =
        StructuralInterface::try_new(&[2, 4], &[[2, 4]], &five_mesh).expect("valid on 5-node mesh");
    let bad_iface = StructuralPartition::try_new(
        unit_mesh,
        ConstrainedStiffness::new(unit_mesh, moduli(), conditions),
        five_interface,
        policy,
    );
    assert!(matches!(
        bad_iface,
        Err(PartitionError::Interface(
            InvalidInterface::NodeOutOfRange {
                position: 1,
                node: 4,
                nodes: 4
            }
        ))
    ));
}

#[test]
fn strain_energy_rejects_misshaped_state_before_assembling() {
    let unit =
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let cells = [[0, 1, 2], [0, 2, 3]];
    let clamped = [
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(0), Component::new(1), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(0), Length::from_base(0.0)),
        PrescribedDisplacement::new(NodeIndex::new(3), Component::new(1), Length::from_base(0.0)),
    ];
    let mesh = SimplexMesh::try_new(&unit, &cells).expect("valid mesh");
    let conditions = DirichletConditions::try_new(&clamped, mesh.node_count()).expect("valid");
    let interface = StructuralInterface::try_new(&[1, 2], &[[1, 2]], &mesh).expect("valid");
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(1e-12),
        RelativeTolerance::from_ratio(0.0),
        100,
    )
    .expect("valid policy");
    let partition = StructuralPartition::try_new(
        mesh,
        ConstrainedStiffness::new(mesh, moduli(), conditions),
        interface,
        policy,
    )
    .expect("valid partition");

    assert_eq!(
        partition.strain_energy(&[Length::from_base(0.0); 3]),
        Err(PartitionError::Solve)
    );
}
