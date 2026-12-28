use std::{collections::VecDeque, f64::consts::PI, marker::PhantomData, ops::Deref, sync::Arc};

use crate::example_pcbs::ExamplePCBs;
use petgraph::{
    Directed,
    graph::{EdgeIndex, NodeIndex},
    prelude::*,
    stable_graph::StableGraph,
    visit::{EdgeRef, IntoEdgeReferences},
};

pub type Coord = (f64, f64);

#[derive(bevy::prelude::Resource)]
pub struct PCB<S: SimulationState> {
    dt_s: f64,
    t_s: f64,
    pub pcb_thickness: f64,
    // Nodes are the coordinates of the trace ends
    graph: StableGraph<Node, Trace, Directed>,
    marker: PhantomData<S>,
}

/// The voltage of every cell of one trace.
#[derive(Debug, Clone)]
pub struct TraceWave {
    pub trace_index: EdgeIndex,
    pub len: f64,
    pub voltages: Vec<f32>,
}

/// The waves on all traces, sent from Bevy to Leptos whenever they change. Cheap to clone.
#[derive(bevy::prelude::Message, Debug, Clone)]
pub struct TraceWaves {
    /// The simulated time that has passed, in seconds.
    pub t_s: f64,
    traces: Arc<Vec<TraceWave>>,
}

impl Deref for TraceWaves {
    type Target = [TraceWave];

    fn deref(&self) -> &Self::Target {
        &self.traces
    }
}

pub trait SimulationState: Send + Sync + 'static {}
pub enum Running {}
pub enum Editable {}
/// A copy that can be looked at, but neither stepped nor edited.
pub enum ReadOnly {}

impl SimulationState for Running {}
impl SimulationState for Editable {}
impl SimulationState for ReadOnly {}

/// An edit to the PCB, sent from Leptos to Bevy.
#[derive(bevy::prelude::Message, Debug, Clone)]
pub enum PcbEdit {
    AddTrace {
        a: NodeIndex,
        b: NodeIndex,
    },
    /// Connects every node to the next one, except where there already is a trace.
    ChainNodes {
        nodes: Vec<NodeIndex>,
    },
    RemoveTrace {
        trace_index: EdgeIndex,
    },
    RemoveNode {
        node_index: NodeIndex,
    },
    UpdateTrace {
        trace_index: EdgeIndex,
        trace: Trace,
    },
    UpdateNode {
        node_index: NodeIndex,
        node: Node,
    },
    SetThickness {
        thickness: f64,
    },
    /// A shorter time step gives every trace more cells.
    SetTimeStep {
        dt_s: f64,
    },
    /// Stops the simulation, and replaces the whole PCB.
    LoadExample(ExamplePCBs),
    /// Stops the simulation, and removes all traces and nodes.
    Clear,
    /// Stops the simulation, and sets the waves and the time back to zero.
    Reset,
}

/// The PCB as it was after the last edit, sent from Bevy to Leptos. Cheap to clone.
#[derive(bevy::prelude::Message, Clone)]
pub struct PcbSnapshot(Arc<PCB<ReadOnly>>);

impl Deref for PcbSnapshot {
    type Target = PCB<ReadOnly>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S: SimulationState> PCB<S> {
    pub fn trace_len(&self, trace: EdgeIndex) -> Option<f64> {
        let (a, b) = self.graph.edge_endpoints(trace)?;
        self.node_dist(NodeIndexOrNode::Index(a), NodeIndexOrNode::Index(b))
    }

    pub fn node_dist(&self, a: NodeIndexOrNode, b: NodeIndexOrNode) -> Option<f64> {
        let get_coord = |node_or_coord: NodeIndexOrNode| -> Option<Coord> {
            match node_or_coord {
                NodeIndexOrNode::Index(node_index) => {
                    self.graph.node_weight(node_index).map(|n| n.coordinates)
                }
                NodeIndexOrNode::Node(node) => Some(node.coordinates),
            }
        };

        let a_coord = get_coord(a)?;

        let b_coord = get_coord(b)?;

        Some(dist(a_coord, b_coord))
    }

    pub fn snapshot(&self) -> PcbSnapshot {
        PcbSnapshot(Arc::new(PCB {
            dt_s: self.dt_s,
            t_s: self.t_s,
            pcb_thickness: self.pcb_thickness,
            graph: self.graph.clone(),
            marker: PhantomData,
        }))
    }

    /// How much time one step simulates, in seconds.
    pub fn dt_s(&self) -> f64 {
        self.dt_s
    }

    pub fn waves(&self) -> TraceWaves {
        let waves = self.graph.edge_references().filter_map(|trace| {
            Some(TraceWave {
                trace_index: trace.id(),
                len: self.trace_len(trace.id())?,
                voltages: trace.weight().cell_voltages().map(|v| v as f32).collect(),
            })
        });
        TraceWaves {
            t_s: self.t_s,
            traces: Arc::new(waves.collect()),
        }
    }

    pub fn get_graph(&self) -> &StableGraph<Node, Trace, Directed> {
        &self.graph
    }

    pub fn get_trace_and_endpoints(
        &self,
        trace_index: EdgeIndex,
    ) -> Option<(&Trace, &Node, &Node)> {
        let trace = self.graph.edge_weight(trace_index)?;

        let (start, end) = self.graph.edge_endpoints(trace_index)?;
        let (start, end) = (self.graph.node_weight(start), self.graph.node_weight(end));

        let (start, end) = start.zip(end)?;

        Some((trace, start, end))
    }

    fn get_all_node_edge_indices(&self, node_index: NodeIndex) -> Vec<EdgeIndex> {
        self.graph
            .edges_directed(node_index, Outgoing)
            .chain(
                self.graph
                    .edges_directed(node_index, Incoming)
                    .filter(|e| e.source() != e.target()),
            )
            .map(|e| e.id())
            .collect()
    }
}

impl PCB<Running> {
    pub fn step(&mut self) {
        let nodes: Vec<_> = self.graph.node_indices().collect();

        for node_index in nodes {
            let node = self.graph[node_index];

            let edge_indices = self.get_all_node_edge_indices(node_index);

            let edge_outgoing_indices: Vec<_> =
                self.graph.edges_directed(node_index, Outgoing).collect();

            let edge_incoming_indices: Vec<_> =
                self.graph.edges_directed(node_index, Incoming).collect();

            let v = match node.element {
                Some(Element::Source {
                    voltage,
                    voltage_ramp,
                    r,
                }) if r == 0.0 => voltage * voltage_ramp.value(self.t_s),
                Some(Element::RToGND(r)) if r == 0.0 => 0.0,
                _ => {
                    let g: f64 = edge_indices
                        .iter()
                        .map(|e| 1.0 / self.graph[*e].impedance)
                        .sum();

                    let g = g + node.element.map_or(0.0, |e| 1.0 / e.r());

                    let v: f64 = edge_outgoing_indices
                        .iter()
                        .map(|e| (e.weight().bwd.front(), e.weight().impedance))
                        .chain(
                            edge_incoming_indices
                                .iter()
                                .filter(|e| e.source() != e.target())
                                .map(|e| (e.weight().fwd.back(), e.weight().impedance)),
                        )
                        .map(|e| 2.0 * e.0.copied().unwrap_or_default() / e.1)
                        .sum();

                    let v = v + node.element.map_or(0.0, |e| match e {
                        Element::RToGND(_) => 0.0,
                        Element::Source {
                            voltage,
                            voltage_ramp,
                            r,
                        } => (voltage * voltage_ramp.value(self.t_s)) / r,
                    });

                    let v = v / g;

                    v
                }
            };

            for edge_index in edge_indices {
                let (source, dest) = match self.graph.edge_endpoints(edge_index) {
                    Some(x) => x,
                    None => continue,
                };

                let trace = match self.graph.edge_weight_mut(edge_index) {
                    Some(t) => t,
                    None => continue,
                };

                if source == node_index {
                    trace.fwd_next[0] = v - trace.bwd.front().copied().unwrap_or_default();
                } else if dest == node_index {
                    let last = trace.nr_of_cells - 1;
                    trace.bwd_next[last] = v - trace.fwd.back().copied().unwrap_or_default();
                }
            }
        }

        let edges: Vec<_> = self.graph.edge_indices().collect();

        for edge_index in edges {
            let len = match self.trace_len(edge_index) {
                Some(len) => len,
                None => continue,
            };

            let trace = match self.graph.edge_weight_mut(edge_index) {
                Some(t) => t,
                None => continue,
            };

            let cell_len = len / trace.nr_of_cells as f64;
            let cell_r = trace.r_per_m * cell_len;

            for j in 0..(trace.nr_of_cells - 1) {
                let a1 = trace.fwd[j];
                let a2 = trace.bwd[j + 1];

                let i = 2.0 * (a1 - a2) / (2.0 * trace.impedance + cell_r);

                trace.fwd_next[j + 1] = a2 + i * trace.impedance;
                trace.bwd_next[j] = a1 - i * trace.impedance;
            }

            trace.bwd.clone_from(&trace.bwd_next);
            trace.fwd.clone_from(&trace.fwd_next);
        }

        self.t_s += self.dt_s;
    }

    pub fn edit(self) -> PCB<Editable> {
        PCB {
            dt_s: self.dt_s,
            t_s: self.t_s,
            pcb_thickness: self.pcb_thickness,
            graph: self.graph,
            marker: PhantomData,
        }
    }
}

impl PCB<Editable> {
    pub fn new(dt_s: f64, pcb_thickness: f64) -> PCB<Editable> {
        PCB {
            dt_s,
            t_s: 0.0,
            pcb_thickness,
            graph: StableGraph::new(),
            marker: PhantomData,
        }
    }

    /// Returns `None` if the edit isn't possible, for example because the index doesn't exist.
    pub fn apply(&mut self, edit: PcbEdit) -> Option<()> {
        match edit {
            PcbEdit::AddTrace { a, b } => self
                .add_trace(a, NodeIndexOrNode::Index(b), Trace::default())
                .map(|_| ()),
            PcbEdit::ChainNodes { nodes } => self.chain_nodes(&nodes),
            PcbEdit::RemoveTrace { trace_index } => self.remove_trace(trace_index).map(|_| ()),
            PcbEdit::RemoveNode { node_index } => self.delete_node(node_index).map(|_| ()),
            // Only the properties: the waves and the number of cells belong to the simulation.
            PcbEdit::UpdateTrace { trace_index, trace } => self.update_trace(trace_index, |t| {
                t.r_per_m = trace.r_per_m;
                t.impedance = trace.impedance;
                t.velocity_m_per_s = trace.velocity_m_per_s;
            }),
            PcbEdit::UpdateNode { node_index, node } => self.update_node(node_index, |n| *n = node),
            // Only changes how the board looks, so the waves can stay.
            PcbEdit::SetThickness { thickness } if thickness > 0.0 => {
                self.pcb_thickness = thickness;
                Some(())
            }
            PcbEdit::SetTimeStep { dt_s } if dt_s > 0.0 => {
                self.dt_s = dt_s;
                for trace_index in self.graph.edge_indices().collect::<Vec<_>>() {
                    self.resize_cells(trace_index);
                }
                self.reset();
                Some(())
            }
            PcbEdit::LoadExample(example) => {
                *self = example.pcb();
                Some(())
            }
            PcbEdit::Clear => {
                self.clear();
                Some(())
            }
            PcbEdit::Reset => {
                self.reset();
                Some(())
            }
            PcbEdit::SetThickness { .. } | PcbEdit::SetTimeStep { .. } => None,
        }
    }

    /// Removes all traces and nodes, but keeps the settings of the board.
    pub fn clear(&mut self) {
        self.graph.clear();
        self.reset();
    }

    pub fn delete_node(&mut self, node_index: NodeIndex) -> Option<Node> {
        self.reset();

        self.graph.remove_node(node_index)
    }

    pub fn with_delete_node(mut self, node_index: NodeIndex) -> (Self, Option<Node>) {
        let node = self.delete_node(node_index);
        (self, node)
    }

    pub fn add_node(&mut self, coord: Coord, element: Option<Element>) -> NodeIndex {
        self.reset();

        self.graph.add_node(Node {
            coordinates: coord,
            element,
        })
    }

    pub fn with_add_node(mut self, coord: Coord, element: Option<Element>) -> (Self, NodeIndex) {
        let node_index = self.add_node(coord, element);
        (self, node_index)
    }

    pub fn update_trace(
        &mut self,
        trace_index: EdgeIndex,
        mut update: impl FnMut(&mut Trace),
    ) -> Option<()> {
        let trace = self.graph.edge_weight_mut(trace_index)?;
        let old = trace.clone();

        update(trace);

        if !trace.is_valid() {
            *trace = old;
            return None;
        }

        self.reset();

        self.resize_cells(trace_index)
    }

    pub fn with_update_trace(
        mut self,
        trace_index: EdgeIndex,
        update: impl FnMut(&mut Trace),
    ) -> (Self, Option<()>) {
        let res = self.update_trace(trace_index, update);
        (self, res)
    }

    pub fn update_node(
        &mut self,
        node_index: NodeIndex,
        mut update: impl FnMut(&mut Node),
    ) -> Option<()> {
        let node = self.graph.node_weight_mut(node_index)?;

        update(node);

        let edge_indices = self.get_all_node_edge_indices(node_index);

        for edge_index in edge_indices {
            self.resize_cells(edge_index);
        }

        self.reset();

        Some(())
    }

    pub fn with_update_node(
        mut self,
        node_index: NodeIndex,
        update: impl FnMut(&mut Node),
    ) -> (Self, Option<()>) {
        let res = self.update_node(node_index, update);
        (self, res)
    }

    fn resize_cells(&mut self, trace_index: EdgeIndex) -> Option<()> {
        let len = self.trace_len(trace_index)?;

        let trace = self.graph.edge_weight_mut(trace_index)?;

        let nr_of_cells = (((len / trace.velocity_m_per_s) / self.dt_s).round() as usize).max(2);

        trace.bwd.resize(nr_of_cells, 0.0);
        trace.fwd.resize(nr_of_cells, 0.0);
        trace.bwd_next.resize(nr_of_cells, 0.0);
        trace.fwd_next.resize(nr_of_cells, 0.0);
        trace.nr_of_cells = nr_of_cells;

        Some(())
    }

    pub fn add_trace(
        &mut self,
        a: NodeIndex,
        b: NodeIndexOrNode,
        trace: Trace,
    ) -> Option<EdgeIndex> {
        if !trace.is_valid() {
            return None;
        }

        let b = match b {
            NodeIndexOrNode::Index(b) if b == a => return None,
            NodeIndexOrNode::Index(b) => b,
            NodeIndexOrNode::Node(_) if !self.graph.contains_node(a) => return None,
            NodeIndexOrNode::Node(node) => self.graph.add_node(node),
        };

        let trace_index = self.graph.try_add_edge(a, b, trace).ok()?;

        self.resize_cells(trace_index);

        self.reset();

        Some(trace_index)
    }

    /// Connects every node to the next one, in order. Pairs that already have a trace, in either
    /// direction, are skipped. Returns `None` without changing anything if a node doesn't exist.
    pub fn chain_nodes(&mut self, nodes: &[NodeIndex]) -> Option<()> {
        if !nodes.iter().all(|node| self.graph.contains_node(*node)) {
            return None;
        }

        for pair in nodes.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a != b && self.graph.find_edge_undirected(a, b).is_none() {
                self.add_trace(a, NodeIndexOrNode::Index(b), Trace::default())?;
            }
        }

        Some(())
    }

    pub fn with_add_trace(
        mut self,
        a: NodeIndex,
        b: NodeIndexOrNode,
        trace: Trace,
    ) -> (Self, Option<EdgeIndex>) {
        let edge_index = self.add_trace(a, b, trace);
        (self, edge_index)
    }

    pub fn remove_trace(&mut self, trace: EdgeIndex) -> Option<Trace> {
        let (a, b) = self.graph.edge_endpoints(trace)?;

        let weight = self.graph.remove_edge(trace);

        let mut remove_node_if_empty = |node: NodeIndex| {
            let unused = self.graph.neighbors_undirected(node).next().is_none();
            let has_element = self
                .graph
                .node_weight(node)
                .map_or(false, |n| n.element.is_some());

            if unused && !has_element {
                self.graph.remove_node(node);
            }
        };

        remove_node_if_empty(a);
        remove_node_if_empty(b);

        self.reset();

        weight
    }

    pub fn with_remove_trace(mut self, trace: EdgeIndex) -> (Self, Option<Trace>) {
        let trace = self.remove_trace(trace);
        (self, trace)
    }

    pub fn reset(&mut self) {
        for edge in self.graph.edge_indices().collect::<Vec<_>>() {
            let w = &mut self.graph[edge];
            w.bwd.iter_mut().for_each(|x| *x = 0.0);
            w.fwd.iter_mut().for_each(|x| *x = 0.0);
        }
        self.t_s = 0.0;
    }

    pub fn simulate(self) -> PCB<Running> {
        PCB {
            dt_s: self.dt_s,
            t_s: self.t_s,
            pcb_thickness: self.pcb_thickness,
            graph: self.graph,
            marker: PhantomData,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum NodeIndexOrNode {
    Index(NodeIndex),
    Node(Node),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub coordinates: Coord,
    pub element: Option<Element>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Element {
    RToGND(f64),
    Source {
        voltage: f64,
        /// 0 to 1
        voltage_ramp: SourceWaveform,
        r: f64,
    },
}

impl Element {
    pub fn r(&self) -> f64 {
        match self {
            Element::RToGND(r) => *r,
            Element::Source {
                voltage: _,
                voltage_ramp: _,
                r,
            } => *r,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SourceWaveform {
    Step { rise_s: f64 },
    Pulse { t0_s: f64, width_s: f64 },
    SineBurst { freq_hz: f64, cycles: f64 },
    CosineRamp { rise_s: f64 },
}

impl SourceWaveform {
    /// Normalized source value at time `t` (seconds). Multiply by the source amplitude.
    pub fn value(&self, t_s: f64) -> f64 {
        match *self {
            SourceWaveform::Step { rise_s } => {
                if rise_s <= 0.0 {
                    return if t_s >= 0.0 { 1.0 } else { 0.0 };
                }
                (t_s / rise_s).clamp(0.0, 1.0) // linear ramp 0 -> 1
            }
            SourceWaveform::CosineRamp { rise_s } => {
                if rise_s <= 0.0 {
                    return if t_s >= 0.0 { 1.0 } else { 0.0 };
                }
                let x = (t_s / rise_s).clamp(0.0, 1.0);
                (1.0 - (PI * x).cos()) / 2.0 // S-curve 0 -> 1
            }
            SourceWaveform::Pulse { t0_s, width_s } => {
                let x = (t_s - t0_s) / width_s;
                (-x * x).exp() // Gaussian, peak 1 at t0
            }
            SourceWaveform::SineBurst { freq_hz, cycles } => {
                if t_s >= 0.0 && t_s < cycles / freq_hz {
                    (2.0 * PI * freq_hz * t_s).sin() // between -1 and 1
                } else {
                    0.0
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Trace {
    pub r_per_m: f64,
    pub impedance: f64,
    pub velocity_m_per_s: f64,
    pub(super) fwd: VecDeque<f64>,
    pub(super) bwd: VecDeque<f64>,
    pub(super) fwd_next: VecDeque<f64>,
    pub(super) bwd_next: VecDeque<f64>,
    pub(super) nr_of_cells: usize,
}

impl Default for Trace {
    fn default() -> Self {
        Trace::new(0.2, 50.0, 1.5e8)
    }
}

impl Trace {
    pub fn new(r_per_m: f64, impedance: f64, velocity_m_per_s: f64) -> Self {
        Trace {
            r_per_m,
            impedance,
            velocity_m_per_s,
            fwd: VecDeque::new(),
            bwd: VecDeque::new(),
            fwd_next: VecDeque::new(),
            bwd_next: VecDeque::new(),
            nr_of_cells: 0,
        }
    }

    pub fn set_r_per_m(&mut self, r_per_m: f64) {
        self.r_per_m = r_per_m;
    }

    pub fn with_r_per_m(mut self, r_per_m: f64) -> Self {
        self.set_r_per_m(r_per_m);
        self
    }

    pub fn set_impedance(&mut self, impedance: f64) {
        self.impedance = impedance;
    }

    pub fn with_impedance(mut self, impedance: f64) -> Self {
        self.set_impedance(impedance);
        self
    }

    pub fn set_velocity_m_per_s(&mut self, velocity_m_per_s: f64) {
        self.velocity_m_per_s = velocity_m_per_s;
    }

    pub fn with_velocity_m_per_s(mut self, velocity_m_per_s: f64) -> Self {
        self.set_velocity_m_per_s(velocity_m_per_s);
        self
    }

    pub fn is_valid(&self) -> bool {
        self.velocity_m_per_s > 0.0 && self.impedance > 0.0 && self.r_per_m >= 0.0
    }

    pub fn cell_voltages(&self) -> impl Iterator<Item = f64> {
        self.fwd.iter().zip(&self.bwd).map(|(f, b)| f + b)
    }
}

pub fn dist(a: Coord, b: Coord) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

impl From<Node> for NodeIndexOrNode {
    fn from(value: Node) -> Self {
        NodeIndexOrNode::Node(value)
    }
}

impl From<NodeIndex> for NodeIndexOrNode {
    fn from(value: NodeIndex) -> Self {
        NodeIndexOrNode::Index(value)
    }
}
