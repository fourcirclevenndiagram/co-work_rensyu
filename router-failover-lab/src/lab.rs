use std::{collections::VecDeque, fmt};

use crate::{
    routing::{RoutingTable, dijkstra},
    topology::{LinkCost, LinkId, LinkState, RouterId, Topology},
};

const VISIBLE_EVENTS: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NetworkEvent {
    SelectSource(RouterId),
    SetLinkState(LinkId, LinkState),
    SetLinkCost(LinkId, LinkCost),
    Reset,
}

#[derive(Debug)]
pub enum AppliedChange {
    Source {
        from: RouterId,
        to: RouterId,
    },
    LinkState {
        link: LinkId,
        state: LinkState,
        cost: LinkCost,
    },
    LinkCost {
        link: LinkId,
        from: LinkCost,
        to: LinkCost,
        state: LinkState,
    },
    Reset,
}

impl fmt::Display for AppliedChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source { from, to } => write!(f, "Source {from} -> {to}"),
            Self::LinkState { link, state, cost } => {
                write!(f, "{link} {state} (cost {cost})")
            }
            Self::LinkCost {
                link,
                from,
                to,
                state,
            } => {
                write!(f, "{link} cost {from} -> {to} ({state})")
            }
            Self::Reset => write!(f, "Default topology and source R1 restored"),
        }
    }
}

#[derive(Debug)]
pub enum EventError {
    UnknownLink(LinkId),
    SameSource(RouterId),
    SameLinkState(LinkId, LinkState),
    SameLinkCost(LinkId, LinkCost),
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnknownLink(link) => write!(f, "There is no link {link}."),
            Self::SameSource(router) => write!(f, "{router} is already the source."),
            Self::SameLinkState(link, state) => write!(f, "{link} is already {state}."),
            Self::SameLinkCost(link, cost) => write!(f, "{link} already has cost {cost}."),
        }
    }
}

pub struct EventRecord {
    pub number: u64,
    pub change: AppliedChange,
    pub routes_changed: usize,
}

pub struct RoutingLab {
    topology: Topology,
    before: Option<RoutingTable>,
    current: RoutingTable,
    history: VecDeque<EventRecord>,
    event_number: u64,
}

impl Default for RoutingLab {
    fn default() -> Self {
        let topology = Topology::default();
        let current = dijkstra(&topology, RouterId::R1);
        Self {
            topology,
            before: None,
            current,
            history: VecDeque::new(),
            event_number: 0,
        }
    }
}

impl RoutingLab {
    pub fn apply(&mut self, event: NetworkEvent) -> Result<(), EventError> {
        let source = self.current.source;
        let (new_source, change) = match event {
            NetworkEvent::SelectSource(to) => {
                if to == source {
                    return Err(EventError::SameSource(to));
                }
                (to, AppliedChange::Source { from: source, to })
            }
            NetworkEvent::SetLinkState(link, state) => {
                let record = self
                    .topology
                    .link_mut(link)
                    .ok_or(EventError::UnknownLink(link))?;
                if record.state == state {
                    return Err(EventError::SameLinkState(link, state));
                }

                record.state = state;
                let cost = record.cost;
                (source, AppliedChange::LinkState { link, state, cost })
            }
            NetworkEvent::SetLinkCost(link, to) => {
                let record = self
                    .topology
                    .link_mut(link)
                    .ok_or(EventError::UnknownLink(link))?;
                let from = record.cost;
                if from == to {
                    return Err(EventError::SameLinkCost(link, to));
                }

                record.cost = to;
                let state = record.state;
                (
                    source,
                    AppliedChange::LinkCost {
                        link,
                        from,
                        to,
                        state,
                    },
                )
            }
            NetworkEvent::Reset => {
                self.topology = Topology::default();
                (RouterId::R1, AppliedChange::Reset)
            }
        };

        let updated = dijkstra(&self.topology, new_source);
        let routes_changed = RouterId::ALL
            .iter()
            .filter(|&&destination| {
                self.current.route_to(destination) != updated.route_to(destination)
            })
            .count();

        self.before = Some(std::mem::replace(&mut self.current, updated));
        self.event_number += 1;
        if self.history.len() == VISIBLE_EVENTS {
            self.history.pop_front();
        }
        self.history.push_back(EventRecord {
            number: self.event_number,
            change,
            routes_changed,
        });
        Ok(())
    }

    pub fn topology(&self) -> &Topology {
        &self.topology
    }

    pub fn before(&self) -> Option<&RoutingTable> {
        self.before.as_ref()
    }

    pub fn current(&self) -> &RoutingTable {
        &self.current
    }

    pub fn recent_events(&self) -> impl Iterator<Item = &EventRecord> {
        self.history.iter().rev()
    }
}
