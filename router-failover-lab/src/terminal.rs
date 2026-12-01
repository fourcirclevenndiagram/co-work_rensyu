use std::io::{self, Write};

use crate::{
    lab::RoutingLab,
    routing::RoutingTable,
    topology::{LinkId, LinkState, RouterId, Topology},
};

const COMMAND_HINT: &str = "source | down | up | cost | path | reset | demo | show | help | quit";

pub struct Terminal {
    pub clear_screen: bool,
    pub prompt: bool,
}

impl Terminal {
    pub fn draw(
        &self,
        out: &mut impl Write,
        lab: &RoutingLab,
        demo_label: Option<&str>,
    ) -> io::Result<()> {
        if self.clear_screen {
            write!(out, "\x1b[2J\x1b[H")?;
        }

        writeln!(
            out,
            "ROUTER FAILOVER LAB  /  {} routers  /  Source {}",
            RouterId::ALL.len(),
            lab.current().source
        )?;
        if let Some(label) = demo_label {
            writeln!(out, "{label}")?;
        }

        draw_links(out, lab.topology())?;
        draw_routing_tables(out, lab.before(), lab.current())?;
        draw_history(out, lab)?;

        if demo_label.is_none() {
            writeln!(out, "{COMMAND_HINT}")?;
        }
        out.flush()
    }

    pub fn write_prompt(&self, out: &mut impl Write) -> io::Result<()> {
        if self.prompt {
            write!(out, "lab> ")?;
            out.flush()?;
        }
        Ok(())
    }
}

fn draw_links(out: &mut impl Write, topology: &Topology) -> io::Result<()> {
    let links = topology.links();
    let up = links
        .iter()
        .filter(|link| link.state == LinkState::Up)
        .count();

    writeln!(out, "LINKS   {up} UP / {} DOWN", links.len() - up)?;
    for row in links.chunks(4) {
        for link in row {
            let cell = format!("{} {:4} {}", link.id, link.state, link.cost);
            write!(out, "{cell:<22}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn draw_routing_tables(
    out: &mut impl Write,
    before: Option<&RoutingTable>,
    after: &RoutingTable,
) -> io::Result<()> {
    let previous_source = before.map_or_else(|| "-".to_string(), |table| table.source.to_string());
    let previous_title = format!("BEFORE ({previous_source})");
    let current_title = format!("CURRENT ({})", after.source);

    writeln!(out, "ROUTES   * changed   |   SELF local   |   > hop")?;
    writeln!(out, "     | {previous_title:40} | {current_title}")?;
    writeln!(
        out,
        "DST  | {:4} {:>11} {:23} | {:4} {:>11} PATH",
        "NEXT", "COST", "PATH", "NEXT", "COST"
    )?;
    writeln!(out, "{:-<5}+{:-<42}+{:-<42}", "", "", "")?;

    for destination in RouterId::ALL {
        let changed =
            before.is_some_and(|table| table.route_to(destination) != after.route_to(destination));
        let marker = if changed { '*' } else { ' ' };
        write!(out, "{destination:<3}{marker} | ")?;
        write_route_cells(out, before, destination)?;
        write!(out, " | ")?;
        write_route_cells(out, Some(after), destination)?;
        writeln!(out)?;
    }
    Ok(())
}

fn write_route_cells(
    out: &mut impl Write,
    table: Option<&RoutingTable>,
    destination: RouterId,
) -> io::Result<()> {
    match table {
        None => write!(out, "{:4} {:>11} {:23}", "-", "-", "-"),
        Some(table) => match table.route_to(destination) {
            None => write!(out, "{:4} {:>11} {:23}", "-", "-", "UNREACHABLE"),
            Some(route) => {
                let next = route
                    .next_hop()
                    .map_or_else(|| "SELF".to_string(), |id| id.to_string());
                write!(out, "{next:4} {:>11} {route:23}", route.cost())
            }
        },
    }
}

fn draw_history(out: &mut impl Write, lab: &RoutingLab) -> io::Result<()> {
    writeln!(out, "RECENT EVENTS  /  newest first")?;
    let mut events = lab.recent_events().peekable();
    if events.peek().is_none() {
        writeln!(out, "  No events yet.")?;
    }

    for event in events {
        writeln!(
            out,
            "  #{:<3} {}  |  routes changed: {}",
            event.number, event.change, event.routes_changed
        )?;
    }
    Ok(())
}

pub fn draw_path_summary(
    out: &mut impl Write,
    table: &RoutingTable,
    destination: RouterId,
) -> io::Result<()> {
    let source = table.source;
    let Some(route) = table.route_to(destination) else {
        return writeln!(out, "Path {source} -> {destination} | UNREACHABLE");
    };

    let next = route
        .next_hop()
        .map_or_else(|| "SELF".to_string(), |id| id.to_string());
    writeln!(
        out,
        "Path {source} -> {destination} | next {next} | cost {} | {route}",
        route.cost()
    )
}

pub fn inspect_path(
    out: &mut impl Write,
    lab: &RoutingLab,
    destination: RouterId,
) -> io::Result<()> {
    let table = lab.current();
    draw_path_summary(out, table, destination)?;
    if let Some(route) = table.route_to(destination) {
        for hop in route.path().windows(2) {
            let id = LinkId::new(hop[0], hop[1]);
            let link = lab
                .topology()
                .link(id)
                .expect("a route hop uses an existing link");
            writeln!(out, "  {} -> {}  (cost {})", hop[0], hop[1], link.cost)?;
        }
    }
    Ok(())
}
