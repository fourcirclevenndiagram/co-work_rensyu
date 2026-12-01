use std::{cmp::Reverse, collections::BinaryHeap, fmt};

use crate::topology::{LinkCost, RouterId, Topology};

// Field order defines priority: lower total cost, then the full router
// sequence in ascending lexicographic order.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Route {
    cost: u64,
    path: Vec<RouterId>,
}

impl Route {
    fn local(source: RouterId) -> Self {
        Self {
            cost: 0,
            path: vec![source],
        }
    }

    fn extend(&self, router: RouterId, link_cost: LinkCost) -> Self {
        let mut path = self.path.clone();
        path.push(router);
        Self {
            cost: self.cost + u64::from(link_cost.get()),
            path,
        }
    }

    pub fn destination(&self) -> RouterId {
        *self.path.last().expect("every route has a source")
    }

    pub fn next_hop(&self) -> Option<RouterId> {
        self.path.get(1).copied()
    }

    pub fn cost(&self) -> u64 {
        self.cost
    }

    pub fn path(&self) -> &[RouterId] {
        &self.path
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self
            .path
            .iter()
            .map(RouterId::to_string)
            .collect::<Vec<_>>()
            .join(">");
        f.pad(&path)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct RoutingTable {
    pub source: RouterId,
    routes: [Option<Route>; RouterId::ALL.len()],
}

impl RoutingTable {
    pub fn route_to(&self, destination: RouterId) -> Option<&Route> {
        self.routes[destination.index()].as_ref()
    }
}

pub fn dijkstra(topology: &Topology, source: RouterId) -> RoutingTable {
    let mut best = std::array::from_fn(|_| None);
    let mut frontier = BinaryHeap::new();
    let initial = Route::local(source);

    best[source.index()] = Some(initial.clone());
    frontier.push(Reverse(initial));

    while let Some(Reverse(candidate)) = frontier.pop() {
        let router = candidate.destination();
        if best[router.index()].as_ref() != Some(&candidate) {
            continue;
        }

        for (next, cost) in topology.active_neighbors(router) {
            let route = candidate.extend(next, cost);
            let known = &mut best[next.index()];
            if known.as_ref().is_none_or(|known| route < *known) {
                *known = Some(route.clone());
                frontier.push(Reverse(route));
            }
        }
    }

    RoutingTable {
        source,
        routes: best,
    }
}
