//! Error-path regressions for [`StructuralInterface`] (#127).

use aequitas::systems::si::quantities::{Length, Stress};
use ares::SimplexMesh;
use ares_coupling::{InvalidInterface, StructuralInterface};

fn unit_square_2d() -> ([[Length<f64>; 2]; 4], [[usize; 3]; 2]) {
    let nodes =
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let cells = [[0, 1, 2], [0, 2, 3]];
    (nodes, cells)
}

#[test]
fn interface_work_rejects_misshaped_state_and_smaller_mesh_without_panicking() {
    let (nodes, cells) = unit_square_2d();
    let mesh = SimplexMesh::try_new(&nodes, &cells).expect("valid mesh");
    let interface = StructuralInterface::try_new(&[1, 2], &[[1, 2]], &mesh).expect("valid");
    let traction = [Stress::from_base(1.0_f64); 2];

    let short = [Length::from_base(0.0_f64); 3];
    assert_eq!(
        interface.interface_work(&mesh, &traction, &short),
        Err(InvalidInterface::MisshapedExchange {
            expected: 8,
            found: 3,
        })
    );

    let long = [Length::from_base(0.0_f64); 10];
    assert_eq!(
        interface.interface_work(&mesh, &traction, &long),
        Err(InvalidInterface::MisshapedExchange {
            expected: 8,
            found: 10,
        })
    );

    let tiny_nodes = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|point| point.map(Length::from_base));
    let small_mesh = SimplexMesh::try_new(&tiny_nodes, &[[0, 1, 2]]).expect("valid 3-node mesh");
    let upper_interface =
        StructuralInterface::try_new(&[2, 3], &[[2, 3]], &mesh).expect("valid on 4-node mesh");
    let state_3 = [Length::from_base(0.0_f64); 6];
    assert_eq!(
        upper_interface.interface_work(&small_mesh, &traction, &state_3),
        Err(InvalidInterface::NodeOutOfRange {
            position: 1,
            node: 3,
            nodes: 3,
        })
    );
}

#[test]
fn try_new_rejects_degenerate_and_non_finite_facets() {
    let (nodes, cells) = unit_square_2d();
    let mesh = SimplexMesh::try_new(&nodes, &cells).expect("valid mesh");
    assert_eq!(
        StructuralInterface::try_new(&[1, 2], &[[1, 1]], &mesh).expect_err("repeated node facet"),
        InvalidInterface::DegenerateFacet { facet: 0 }
    );

    // 3-D tet with collinear interface facet `[0, 1, 2]` (node 2 sits at midpoint of 0..1).
    let nodes_3d = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ]
    .map(|point| point.map(Length::from_base));
    let mesh_3d =
        SimplexMesh::try_new(&nodes_3d, &[[0, 1, 3, 4]]).expect("valid 3-D tet (node 2 unused)");
    assert_eq!(
        StructuralInterface::try_new(&[0, 1, 2, 3], &[[0, 1, 3], [0, 1, 2]], &mesh_3d)
            .expect_err("collinear second facet"),
        InvalidInterface::DegenerateFacet { facet: 1 }
    );

    // Unreferenced node carrying NaN produces a non-finite facet.
    let nan_nodes = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [f64::NAN, 0.0]]
        .map(|point| point.map(Length::from_base));
    let nan_mesh = SimplexMesh::try_new(&nan_nodes, &[[0, 1, 2]]).expect("valid cell ignores 3");
    assert_eq!(
        StructuralInterface::try_new(&[0, 3], &[[0, 3]], &nan_mesh).expect_err("non-finite facet"),
        InvalidInterface::NonFiniteFacet { facet: 0 }
    );
}

#[test]
fn write_displacement_reports_exchange_position_on_out_of_range_node() {
    let (nodes, cells) = unit_square_2d();
    let mesh = SimplexMesh::try_new(&nodes, &cells).expect("valid mesh");
    let interface = StructuralInterface::try_new(&[1, 2], &[[1, 2]], &mesh).expect("valid");
    let short_state = [Length::from_base(0.0_f64); 4];
    let mut out = [Length::from_base(0.0_f64); 4];
    assert_eq!(
        interface.write_displacement(&short_state, &mut out),
        Err(InvalidInterface::NodeOutOfRange {
            position: 1,
            node: 2,
            nodes: 2,
        })
    );
}
