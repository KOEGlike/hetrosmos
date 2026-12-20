use std::f64::consts::PI;

use petgraph::{
    Directed,
    graph::{EdgeIndex, NodeIndex},
    stable_graph::StableGraph,
};

pub type Coord = (f64, f64);

pub struct PCB {
    dt_s: f64,
    pub pcb_thickness: f64,
    // Nodes are the coordinates of the trace ends
    traces: StableGraph<Node, Trace, Directed>,
}

impl PCB {
    pub fn new(dt_s: f64, pcb_thickness: f64) -> PCB {
        PCB {
            dt_s,
            pcb_thickness,
            traces: StableGraph::new(),
        }
    }

    pub fn step(&mut self) {
        for edge in self.traces.edges(a) {}
    }

    pub fn add_trace(&mut self, a: NodeIndex, b: NodeOrCoord, trace: Trace) -> Option<EdgeIndex> {
        let len = self.node_dist(NodeOrCoord::Node(a), b)?;

        let nr_of_cells = (((trace.velocity_m_per_s / len) / self.dt_s).round() as usize).max(1);

        let b = match b {
            NodeOrCoord::Node(b) => (b),
            NodeOrCoord::Coordinate(b_coord) => self.traces.add_node(Node {
                coordinates: b_coord,
                element: None,
            }),
        };

        Some(self.traces.add_edge(
            a,
            b,
            Trace {
                fwd: vec![0.0; nr_of_cells],
                fwd_next: vec![0.0; nr_of_cells],
                bwd: vec![0.0; nr_of_cells],
                bwd_next: vec![0.0; nr_of_cells],
                ..trace
            },
        ))
    }

    pub fn trace_len(&self, trace: EdgeIndex) -> Option<f64> {
        let (a, b) = self.traces.edge_endpoints(trace)?;
        self.node_dist(NodeOrCoord::Node(a), NodeOrCoord::Node(b))
    }

    pub fn node_dist(&self, a: NodeOrCoord, b: NodeOrCoord) -> Option<f64> {
        let get_coord = |node_or_coord: NodeOrCoord| -> Option<Coord> {
            match node_or_coord {
                NodeOrCoord::Node(node) => self.traces.node_weight(node).map(|n| n.coordinates),
                NodeOrCoord::Coordinate(coord) => Some(coord),
            }
        };

        let a_coord = get_coord(a)?;

        let b_coord = get_coord(b)?;

        Some(Self::dist(a_coord, b_coord))
    }

    pub fn dist(a: Coord, b: Coord) -> f64 {
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    pub fn remove_trace(&mut self, trace: EdgeIndex) -> Option<Trace> {
        let (a, b) = self.traces.edge_endpoints(trace)?;

        let weight = self.traces.remove_edge(trace);

        let mut remove_node_if_empty = |node: NodeIndex| {
            let unused = self.traces.neighbors_undirected(node).next().is_none();
            let has_element = self
                .traces
                .node_weight(node)
                .map_or(false, |n| n.element.is_some());

            if unused && !has_element {
                self.traces.remove_node(node);
            }
        };

        remove_node_if_empty(a);
        remove_node_if_empty(b);

        weight
    }

    pub fn get_traces(&self) -> &StableGraph<Node, Trace, Directed> {
        &self.traces
    }
}

#[derive(Clone, Copy, Debug)]
pub enum NodeOrCoord {
    Node(NodeIndex),
    Coordinate(Coord),
}

pub struct Node {
    pub coordinates: Coord,
    pub element: Option<Element>,
}

pub enum Element {
    RToGND(f64),
    Source {
        voltage: f64,
        /// 0 to 1
        voltage_ramp: SourceWaveform,
        r: f64,
    },
}

pub enum SourceWaveform {
    Step { rise_s: f64 },
    Pulse { t0_s: f64, width_s: f64 },
    SineBurst { freq_hz: f64, cycles: f64 },
    CosineRamp { rise_s: f64 },
}

impl SourceWaveform {
    /// Normalised source value at time `t` (seconds). Multiply by the source amplitude.
    pub fn value(&self, t: f64) -> f64 {
        match *self {
            SourceWaveform::Step { rise_s } => {
                if rise_s <= 0.0 {
                    return if t >= 0.0 { 1.0 } else { 0.0 };
                }
                (t / rise_s).clamp(0.0, 1.0) // linear ramp 0 -> 1
            }
            SourceWaveform::CosineRamp { rise_s } => {
                if rise_s <= 0.0 {
                    return if t >= 0.0 { 1.0 } else { 0.0 };
                }
                let x = (t / rise_s).clamp(0.0, 1.0);
                (1.0 - (PI * x).cos()) / 2.0 // S-curve 0 -> 1
            }
            SourceWaveform::Pulse { t0_s, width_s } => {
                let x = (t - t0_s) / width_s;
                (-x * x).exp() // Gaussian, peak 1 at t0
            }
            SourceWaveform::SineBurst { freq_hz, cycles } => {
                if t >= 0.0 && t < cycles / freq_hz {
                    (2.0 * PI * freq_hz * t).sin() // between -1 and 1
                } else {
                    0.0
                }
            }
        }
    }
}

pub struct Trace {
    pub r_per_m: f64,
    pub impedance: f64,
    pub velocity_m_per_s: f64,
    pub(super) fwd: Vec<f64>,
    pub(super) bwd: Vec<f64>,
    pub(super) fwd_next: Vec<f64>,
    pub(super) bwd_next: Vec<f64>,
}
