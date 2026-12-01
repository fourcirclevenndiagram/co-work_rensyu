use crate::{
    lab::NetworkEvent,
    topology::{LinkCost, LinkId, LinkState, RouterId},
};

pub const COMMAND_HELP: &str = "\
  source Rn       Select a source router.
  down Ra Rb      Disable both directions of the link.
  up Ra Rb        Restore the link at its last configured cost.
  cost Ra Rb N    Set a link cost (1..4294967295), even while DOWN.
  path Rn         Inspect a destination and the cost of each active hop.
  reset           Restore default links, costs and source R1.
  demo            Play the automatic failover and recovery demo.
  show            Redraw the current lab.
  help            Show this command list.
  quit            Exit the lab.\n";

pub enum Command {
    Apply(NetworkEvent),
    Path(RouterId),
    Show,
    Help,
    Demo,
    Quit,
}

pub fn parse_command(input: &str) -> Result<Command, String> {
    let tokens: Vec<_> = input.split_whitespace().collect();
    match tokens.as_slice() {
        ["source", router] => Ok(Command::Apply(NetworkEvent::SelectSource(router.parse()?))),
        ["down", a, b] => parse_link_state(a, b, LinkState::Down),
        ["up", a, b] => parse_link_state(a, b, LinkState::Up),
        ["cost", a, b, cost] => {
            let id = parse_link(a, b)?;
            let cost = cost
                .parse::<LinkCost>()
                .map_err(|_| "Cost must be an integer from 1 to 4294967295.".to_string())?;
            Ok(Command::Apply(NetworkEvent::SetLinkCost(id, cost)))
        }
        ["path", router] => Ok(Command::Path(router.parse()?)),
        ["reset"] => Ok(Command::Apply(NetworkEvent::Reset)),
        [] | ["show"] => Ok(Command::Show),
        ["help"] => Ok(Command::Help),
        ["demo"] => Ok(Command::Demo),
        ["quit"] => Ok(Command::Quit),
        [name, ..] => Err(format!(
            "Unknown command or invalid arguments: {name:?}. Try help."
        )),
    }
}

fn parse_link(a: &str, b: &str) -> Result<LinkId, String> {
    let a: RouterId = a.parse()?;
    let b: RouterId = b.parse()?;
    if a == b {
        return Err("A link needs two different routers.".to_string());
    }

    Ok(LinkId::new(a, b))
}

fn parse_link_state(a: &str, b: &str, state: LinkState) -> Result<Command, String> {
    let link = parse_link(a, b)?;
    Ok(Command::Apply(NetworkEvent::SetLinkState(link, state)))
}
