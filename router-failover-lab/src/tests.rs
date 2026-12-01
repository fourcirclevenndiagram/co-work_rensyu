use crate::{
    lab::{EventError, NetworkEvent, RoutingLab},
    routing::RoutingTable,
    topology::{LinkCost, LinkId, LinkState, RouterId, RouterId::*},
};

fn assert_route(table: &RoutingTable, destination: RouterId, cost: u64, path: &[RouterId]) {
    let route = table
        .route_to(destination)
        .expect("destination is reachable");
    assert_eq!(route.cost(), cost);
    assert_eq!(route.path(), path);
    assert_eq!(route.next_hop(), path.get(1).copied());
}

fn change_state(lab: &mut RoutingLab, a: RouterId, b: RouterId, state: LinkState) {
    lab.apply(NetworkEvent::SetLinkState(LinkId::new(a, b), state))
        .unwrap();
}

fn change_cost(lab: &mut RoutingLab, a: RouterId, b: RouterId, cost: u32) {
    lab.apply(NetworkEvent::SetLinkCost(
        LinkId::new(a, b),
        LinkCost::new(cost).unwrap(),
    ))
    .unwrap();
}

#[test]
fn default_table_contains_all_expected_routes() {
    let lab = RoutingLab::default();
    let table = lab.current();

    assert_eq!(lab.topology().links().len(), 10);
    assert_eq!(table.source, R1);
    assert_route(table, R1, 0, &[R1]);
    assert_route(table, R2, 2, &[R1, R2]);
    assert_route(table, R3, 2, &[R1, R3]);
    assert_route(table, R4, 3, &[R1, R4]);
    assert_route(table, R5, 4, &[R1, R2, R5]);
    assert_route(table, R6, 5, &[R1, R4, R6]);
    assert_route(table, R7, 5, &[R1, R2, R5, R7]);
    assert_route(table, R8, 8, &[R1, R2, R5, R7, R8]);
}

#[test]
fn failures_use_both_detours_and_keep_the_previous_table() {
    let mut lab = RoutingLab::default();

    change_state(&mut lab, R1, R2, LinkState::Down);
    assert_route(lab.before().unwrap(), R8, 8, &[R1, R2, R5, R7, R8]);
    assert_route(lab.current(), R8, 8, &[R1, R3, R5, R7, R8]);

    change_state(&mut lab, R1, R3, LinkState::Down);
    assert_route(lab.before().unwrap(), R8, 8, &[R1, R3, R5, R7, R8]);
    assert_route(lab.current(), R8, 11, &[R1, R4, R6, R5, R7, R8]);
}

#[test]
fn a_bidirectional_leaf_failure_isolates_r8() {
    let mut lab = RoutingLab::default();

    change_state(&mut lab, R8, R7, LinkState::Down);
    assert!(lab.current().route_to(R8).is_none());
    assert_route(lab.current(), R7, 5, &[R1, R2, R5, R7]);
    assert_route(lab.before().unwrap(), R8, 8, &[R1, R2, R5, R7, R8]);

    lab.apply(NetworkEvent::SelectSource(R8)).unwrap();
    for destination in [R1, R2, R3, R4, R5, R6, R7] {
        assert!(lab.current().route_to(destination).is_none());
    }
    assert_route(lab.current(), R8, 0, &[R8]);
    assert_eq!(lab.before().unwrap().source, R1);
}

#[test]
fn recovery_uses_latest_cost_including_an_edit_while_down() {
    let mut lab = RoutingLab::default();

    change_cost(&mut lab, R7, R8, 9);
    assert_route(lab.current(), R8, 14, &[R1, R2, R5, R7, R8]);
    change_state(&mut lab, R7, R8, LinkState::Down);
    change_cost(&mut lab, R8, R7, 12);
    assert!(lab.current().route_to(R8).is_none());
    assert_eq!(lab.recent_events().next().unwrap().routes_changed, 0);

    change_state(&mut lab, R8, R7, LinkState::Up);
    assert!(lab.before().unwrap().route_to(R8).is_none());
    assert_route(lab.current(), R8, 17, &[R1, R2, R5, R7, R8]);

    change_state(&mut lab, R7, R8, LinkState::Down);
    change_state(&mut lab, R7, R8, LinkState::Up);
    assert_route(lab.current(), R8, 17, &[R1, R2, R5, R7, R8]);
}

#[test]
fn tie_break_compares_the_full_path_after_a_shared_next_hop() {
    let mut lab = RoutingLab::default();
    lab.apply(NetworkEvent::SelectSource(R8)).unwrap();

    assert_route(lab.current(), R1, 8, &[R8, R7, R5, R2, R1]);
    change_state(&mut lab, R1, R2, LinkState::Down);
    assert_route(lab.current(), R1, 8, &[R8, R7, R5, R3, R1]);
    change_state(&mut lab, R1, R2, LinkState::Up);
    assert_route(lab.current(), R1, 8, &[R8, R7, R5, R2, R1]);
}

#[test]
fn tie_break_prioritizes_router_order_over_hop_count() {
    let mut lab = RoutingLab::default();

    change_cost(&mut lab, R1, R3, 6);
    assert_route(lab.current(), R3, 6, &[R1, R2, R5, R3]);
}

#[test]
fn sum_of_costs_can_exceed_a_single_links_maximum() {
    let mut lab = RoutingLab::default();

    change_cost(&mut lab, R7, R8, u32::MAX);
    assert_route(
        lab.current(),
        R8,
        u64::from(u32::MAX) + 5,
        &[R1, R2, R5, R7, R8],
    );
}

#[test]
fn reset_restores_defaults_and_retains_the_before_snapshot() {
    let mut lab = RoutingLab::default();
    change_cost(&mut lab, R7, R8, 40);
    change_state(&mut lab, R1, R2, LinkState::Down);
    lab.apply(NetworkEvent::SelectSource(R8)).unwrap();

    lab.apply(NetworkEvent::Reset).unwrap();

    assert_eq!(lab.before().unwrap().source, R8);
    assert_eq!(lab.current(), RoutingLab::default().current());
    assert!(
        lab.topology()
            .links()
            .iter()
            .all(|link| link.state == LinkState::Up)
    );
    assert_eq!(
        lab.topology().link(LinkId::new(R7, R8)).unwrap().cost.get(),
        3
    );
    assert_eq!(lab.recent_events().next().unwrap().number, 4);
}

#[test]
fn rejected_events_keep_the_last_successful_comparison() {
    let mut lab = RoutingLab::default();
    change_state(&mut lab, R1, R2, LinkState::Down);

    let missing = lab.apply(NetworkEvent::SetLinkState(
        LinkId::new(R1, R8),
        LinkState::Down,
    ));
    assert!(matches!(missing, Err(EventError::UnknownLink(_))));

    let redundant = lab.apply(NetworkEvent::SetLinkState(
        LinkId::new(R2, R1),
        LinkState::Down,
    ));
    assert!(matches!(redundant, Err(EventError::SameLinkState(..))));

    assert_route(lab.before().unwrap(), R8, 8, &[R1, R2, R5, R7, R8]);
    assert_route(lab.current(), R8, 8, &[R1, R3, R5, R7, R8]);
    assert_eq!(lab.recent_events().count(), 1);
}
