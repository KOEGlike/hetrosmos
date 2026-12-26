use crate::simulation::{Editable, Element, NodeIndexOrNode, PCB, SourceWaveform, Trace};

#[derive(Debug, Clone, Copy)]
pub enum ExamplePCBs {
    Landing,
    ImpedanceMatching,
    TerminationRes,
    Branching,
}

impl ExamplePCBs {
    pub const fn title(&self) -> &'static str {
        match self {
            ExamplePCBs::Landing => "Landing",
            ExamplePCBs::ImpedanceMatching => "Impedance Matching",
            ExamplePCBs::TerminationRes => "Termination Resistor",
            ExamplePCBs::Branching => "Branching",
        }
    }

    pub fn pcb(&self) -> PCB<Editable> {
        let mut pcb: PCB<Editable> = PCB::new(5e-10 / 5.0, 1.0);

        let vel = 1.5e8;
        let r_per_m = 5.0;

        let source = Element::Source {
            voltage: 3.0,
            voltage_ramp: SourceWaveform::CosineRamp { rise_s: 5e-9 },
            r: 50.0,
        };

        let trace_50_ohm = Trace::new(r_per_m, 50.0, vel);
        let element_50_ohm = Element::RToGND(50.0);

        match self {
            ExamplePCBs::Landing => {
                let a = pcb.add_node((0.0, 0.0), Some(source));
                let b = pcb.add_node((3.0, 0.0), None);
                let c = pcb.add_node((9.0, 6.0), Some(Element::RToGND(50.0)));
                let d = pcb.add_node((6.0, -3.0), None);
                let e = pcb.add_node((9.0, -6.0), None);

                pcb.add_trace(a, b.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(b, c.into(), trace_50_ohm.clone()).unwrap();

                pcb.add_trace(
                    d,
                    NodeIndexOrNode::Index(e),
                    trace_50_ohm.with_impedance(100.0),
                )
                .unwrap();
            }
            ExamplePCBs::ImpedanceMatching => {
                let center_offset = 2.0;

                let a1 = pcb.add_node((center_offset, 0.0), Some(source));
                let b1 = pcb.add_node((center_offset, 3.0), None);
                let c1 = pcb.add_node((center_offset, 6.0), Some(element_50_ohm));

                pcb.add_trace(a1, b1.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b1, c1.into(), trace_50_ohm.clone()).unwrap();

                let a2 = pcb.add_node((-center_offset, 0.0), Some(source));
                let b2 = pcb.add_node((-center_offset, 3.0), None);
                let c2 = pcb.add_node((-center_offset, 6.0), Some(element_50_ohm));

                pcb.add_trace(a2, b2.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b2, c2.into(), trace_50_ohm.with_impedance(100.0))
                    .unwrap();
            }
            ExamplePCBs::TerminationRes => {
                let center_offset = 2.0;

                let a1 = pcb.add_node((center_offset, 0.0), Some(source));
                let b1 = pcb.add_node((center_offset, 3.0), None);
                let c1 = pcb.add_node((center_offset, 6.0), Some(element_50_ohm));

                pcb.add_trace(a1, b1.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b1, c1.into(), trace_50_ohm.clone()).unwrap();

                let a2 = pcb.add_node((-center_offset, 0.0), Some(source));
                let b2 = pcb.add_node((-center_offset, 3.0), Some(element_50_ohm));
                let c2 = pcb.add_node((-center_offset, 6.0), None);

                pcb.add_trace(a2, b2.into(), trace_50_ohm.clone()).unwrap();
                pcb.add_trace(b2, c2.into(), trace_50_ohm).unwrap();
            }
            ExamplePCBs::Branching => todo!(),
        }

        pcb
    }
}
