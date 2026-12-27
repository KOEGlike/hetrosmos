use crate::simulation::{Editable, Element, NodeIndexOrNode, PCB, SourceWaveform, Trace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExamplePCBs {
    Landing,
    ImpedanceMatching,
    TerminationResistors,
    Branching,
}

impl ExamplePCBs {
    pub const ALL: [ExamplePCBs; 4] = [
        ExamplePCBs::Landing,
        ExamplePCBs::TerminationResistors,
        ExamplePCBs::ImpedanceMatching,
        ExamplePCBs::Branching,
    ];

    pub const fn title(&self) -> &'static str {
        match self {
            ExamplePCBs::Landing => "Landing",
            ExamplePCBs::ImpedanceMatching => "Impedance Matching",
            ExamplePCBs::TerminationResistors => "Termination Resistors",
            ExamplePCBs::Branching => "Branching",
        }
    }

    pub const fn article(&self) -> &'static str {
        match self {
            ExamplePCBs::Landing => include_str!("articles/landing.md"),
            ExamplePCBs::ImpedanceMatching => include_str!("articles/impedance_matching.md"),
            ExamplePCBs::TerminationResistors => include_str!("articles/termination_resistors.md"),
            ExamplePCBs::Branching => include_str!("articles/branching.md"),
        }
    }

    pub fn pcb(&self) -> PCB<Editable> {
        let mut pcb: PCB<Editable> = PCB::new(5e-10 / 5.0, 1.0);

        let vel = 1.5e8;
        let r_per_m = 5.0;

        let source = Element::Source {
            voltage: 1.5,
            voltage_ramp: SourceWaveform::CosineRamp { rise_s: 5e-9 },
            r: 0.0,
        };

        let trace_50_ohm = Trace::new(r_per_m, 50.0, vel);
        let trace_100_ohm = trace_50_ohm.clone().with_impedance(100.0);

        let element_10_ohm = Element::RToGND(10.0);
        let element_50_ohm = Element::RToGND(50.0);
        let element_100_ohm = Element::RToGND(100.0);

        match self {
            ExamplePCBs::Landing => {
                let a = pcb.add_node((-1.0, 0.0), Some(source));
                let b = pcb.add_node((2.0, 0.0), None);
                let c = pcb.add_node((4.0, 4.0), Some(element_50_ohm));
                let d = pcb.add_node((4.0, -2.0), None);
                let e = pcb.add_node((6.0, -4.0), None);

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(b, d.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(d, NodeIndexOrNode::Index(e), trace_100_ohm.clone())
                    .unwrap();
            }
            ExamplePCBs::ImpedanceMatching => {
                let center_offset = 2.0;

                let a = pcb.add_node((center_offset, 0.0), Some(source));
                let b = pcb.add_node((center_offset, 3.0), None);
                let c = pcb.add_node((center_offset, 6.0), Some(element_50_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                let a = pcb.add_node((-center_offset, 0.0), Some(source));
                let b = pcb.add_node((-center_offset, 3.0), None);
                let c = pcb.add_node((-center_offset, 6.0), Some(element_100_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_100_ohm.clone()).unwrap();
            }
            ExamplePCBs::TerminationResistors => {
                let center_offset = 4.0;

                let a = pcb.add_node((2.0 * center_offset, 0.0), Some(source));
                let b = pcb.add_node((2.0 * center_offset, 3.0), Some(element_50_ohm));
                let c = pcb.add_node((2.0 * center_offset, 6.0), None);

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                let a = pcb.add_node((center_offset, 0.0), Some(source));
                let b = pcb.add_node((center_offset, 3.0), None);
                let c = pcb.add_node((center_offset, 6.0), Some(element_10_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                let a = pcb.add_node((0.0, 0.0), Some(source));
                let b = pcb.add_node((0.0, 3.0), None);
                let c = pcb.add_node((0.0, 6.0), Some(element_50_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                let a = pcb.add_node((-center_offset, 0.0), Some(source));
                let b = pcb.add_node((-center_offset, 3.0), None);
                let c = pcb.add_node((-center_offset, 6.0), Some(element_100_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();
            }
            ExamplePCBs::Branching => {
                let center_offset = 3.0;
                let second_offset = 2.0;

                let a = pcb.add_node((center_offset, 0.0), Some(source));
                let b = pcb.add_node((center_offset, 3.0), None);
                let c = pcb.add_node((center_offset - second_offset, 6.0), Some(element_100_ohm));
                let d = pcb.add_node((center_offset + second_offset, 6.0), Some(element_100_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_100_ohm.clone()).unwrap();
                pcb.add_trace(b, d.into(), trace_100_ohm.clone()).unwrap();

                let a = pcb.add_node((-center_offset, 0.0), Some(source));
                let b = pcb.add_node((-center_offset, 3.0), None);
                let c = pcb.add_node((-center_offset - second_offset, 6.0), Some(element_100_ohm));
                let d = pcb.add_node((-center_offset + second_offset, 6.0), Some(element_100_ohm));

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b, d.into(), trace_50_ohm.clone()).unwrap();
            }
        }

        pcb
    }
}
