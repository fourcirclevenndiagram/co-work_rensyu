use std::{fmt, num::NonZeroU32, str::FromStr};

pub type LinkCost = NonZeroU32;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RouterId {
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
}

impl RouterId {
    pub const ALL: [Self; 8] = [
        Self::R1,
        Self::R2,
        Self::R3,
        Self::R4,
        Self::R5,
        Self::R6,
        Self::R7,
        Self::R8,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for RouterId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
            Self::R4 => "R4",
            Self::R5 => "R5",
            Self::R6 => "R6",
            Self::R7 => "R7",
            Self::R8 => "R8",
        })
    }
}

impl FromStr for RouterId {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let digits = input.strip_prefix('R').or_else(|| input.strip_prefix('r'));
        match digits {
            Some("1") => Ok(Self::R1),
            Some("2") => Ok(Self::R2),
            Some("3") => Ok(Self::R3),
            Some("4") => Ok(Self::R4),
            Some("5") => Ok(Self::R5),
            Some("6") => Ok(Self::R6),
            Some("7") => Ok(Self::R7),
            Some("8") => Ok(Self::R8),
            _ => Err(format!("Unknown router {input:?}. Use R1 through R8.")),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LinkId {
    first: RouterId,
    second: RouterId,
}

impl LinkId {
    pub fn new(a: RouterId, b: RouterId) -> Self {
        let [first, second] = if a <= b { [a, b] } else { [b, a] };
        Self { first, second }
    }

    fn neighbor(self, router: RouterId) -> Option<RouterId> {
        match router {
            router if router == self.first => Some(self.second),
            router if router == self.second => Some(self.first),
            _ => None,
        }
    }
}

impl fmt::Display for LinkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.first, self.second)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinkState {
    Up,
    Down,
}

impl fmt::Display for LinkState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Up => "UP",
            Self::Down => "DOWN",
        })
    }
}

#[derive(Debug)]
pub struct Link {
    pub id: LinkId,
    pub state: LinkState,
    pub cost: LinkCost,
}

impl Link {
    fn new(a: RouterId, b: RouterId, cost: u32) -> Self {
        Self {
            id: LinkId::new(a, b),
            state: LinkState::Up,
            cost: LinkCost::new(cost).expect("default link cost must be positive"),
        }
    }
}

pub struct Topology {
    links: [Link; 10],
}

impl Default for Topology {
    fn default() -> Self {
        use RouterId::*;

        Self {
            links: [
                Link::new(R1, R2, 2),
                Link::new(R1, R3, 2),
                Link::new(R1, R4, 3),
                Link::new(R2, R5, 2),
                Link::new(R3, R5, 2),
                Link::new(R4, R6, 2),
                Link::new(R5, R6, 2),
                Link::new(R5, R7, 1),
                Link::new(R6, R7, 4),
                Link::new(R7, R8, 3),
            ],
        }
    }
}

impl Topology {
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn link(&self, id: LinkId) -> Option<&Link> {
        self.links.iter().find(|link| link.id == id)
    }

    pub fn link_mut(&mut self, id: LinkId) -> Option<&mut Link> {
        self.links.iter_mut().find(|link| link.id == id)
    }

    pub fn active_neighbors(
        &self,
        router: RouterId,
    ) -> impl Iterator<Item = (RouterId, LinkCost)> + '_ {
        self.links
            .iter()
            .filter(|link| link.state == LinkState::Up)
            .filter_map(move |link| link.id.neighbor(router).map(|next| (next, link.cost)))
    }
}
