use std::{
    io::{self, Write},
    thread,
    time::Duration,
};

use crate::{
    lab::{NetworkEvent, RoutingLab},
    terminal::{Terminal, draw_path_summary},
    topology::{LinkCost, LinkId, LinkState, RouterId},
};

struct DemoStep {
    label: &'static str,
    event: Option<NetworkEvent>,
}

fn demo_steps() -> [DemoStep; 9] {
    use LinkState::{Down, Up};
    use NetworkEvent::{SetLinkCost, SetLinkState};
    use RouterId::*;

    let primary = LinkId::new(R1, R2);
    let equal_cost = LinkId::new(R1, R3);
    let last_hop = LinkId::new(R7, R8);

    [
        DemoStep {
            label: "Normal route: R2 wins the tie with R3",
            event: None,
        },
        DemoStep {
            label: "Primary fails: detour through R3 at the same cost",
            event: Some(SetLinkState(primary, Down)),
        },
        DemoStep {
            label: "Second failure: higher-cost detour through R4",
            event: Some(SetLinkState(equal_cost, Down)),
        },
        DemoStep {
            label: "R7-R8 fails: R8 is isolated",
            event: Some(SetLinkState(last_hop, Down)),
        },
        DemoStep {
            label: "Change the stored cost of R7-R8 to 4 while DOWN",
            event: Some(SetLinkCost(last_hop, LinkCost::new(4).unwrap())),
        },
        DemoStep {
            label: "Restore R7-R8 at cost 4: R8 is reachable again",
            event: Some(SetLinkState(last_hop, Up)),
        },
        DemoStep {
            label: "Restore R1-R3: the shorter detour returns",
            event: Some(SetLinkState(equal_cost, Up)),
        },
        DemoStep {
            label: "Restore R1-R2: the tie again goes through R2",
            event: Some(SetLinkState(primary, Up)),
        },
        DemoStep {
            label: "Restore cost 3 on R7-R8: back to the baseline",
            event: Some(SetLinkCost(last_hop, LinkCost::new(3).unwrap())),
        },
    ]
}

pub fn play_demo(out: &mut impl Write, terminal: &Terminal, delay: Duration) -> io::Result<()> {
    let mut demo = RoutingLab::default();
    let steps = demo_steps();
    let step_count = steps.len();

    for (index, step) in steps.into_iter().enumerate() {
        if let Some(event) = step.event {
            demo.apply(event)
                .expect("each step is valid in the default lab");
        }

        let label = format!("DEMO {}/{}   {}", index + 1, step_count, step.label);
        terminal.draw(out, &demo, Some(&label))?;
        draw_path_summary(out, demo.current(), RouterId::R8)?;
        out.flush()?;
        thread::sleep(delay);
    }
    Ok(())
}
