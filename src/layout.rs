//! Árvore de divisões de uma aba, como `src/renderer/src/lib/layout.ts`:
//! cada nó é um painel ou uma divisão (lado a lado ou empilhada) com fração `ratio`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitZone {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropZone {
    Left,
    Right,
    Top,
    Bottom,
    Center,
}

impl DropZone {
    /// Borda de divisão correspondente (o centro não divide).
    pub fn split(self) -> SplitZone {
        match self {
            DropZone::Left | DropZone::Center => SplitZone::Left,
            DropZone::Right => SplitZone::Right,
            DropZone::Top => SplitZone::Top,
            DropZone::Bottom => SplitZone::Bottom,
        }
    }
}

impl From<SplitZone> for DropZone {
    fn from(zone: SplitZone) -> DropZone {
        match zone {
            SplitZone::Left => DropZone::Left,
            SplitZone::Right => DropZone::Right,
            SplitZone::Top => DropZone::Top,
            SplitZone::Bottom => DropZone::Bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Lado a lado.
    Row,
    /// Empilhado.
    Column,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Pane(u64),
    Split {
        direction: Direction,
        ratio: f32,
        first: Box<Node>,
        second: Box<Node>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

fn direction_for(zone: SplitZone) -> Direction {
    match zone {
        SplitZone::Left | SplitZone::Right => Direction::Row,
        SplitZone::Top | SplitZone::Bottom => Direction::Column,
    }
}

fn split(incoming: Node, existing: Node, zone: SplitZone) -> Node {
    let incoming_first = matches!(zone, SplitZone::Left | SplitZone::Top);
    let (first, second) = if incoming_first {
        (incoming, existing)
    } else {
        (existing, incoming)
    };
    Node::Split {
        direction: direction_for(zone),
        ratio: 0.5,
        first: Box::new(first),
        second: Box::new(second),
    }
}

/// Insere `incoming` ao redor do painel `target`, sem limite de profundidade.
pub fn insert_at(node: Node, target: u64, incoming: Node, zone: SplitZone) -> Node {
    match node {
        Node::Pane(id) if id == target => split(incoming, Node::Pane(id), zone),
        Node::Pane(id) => Node::Pane(id),
        Node::Split {
            direction,
            ratio,
            first,
            second,
        } => {
            let first_next = insert_at(*first, target, incoming.clone(), zone);
            let second_next = insert_at(*second, target, incoming, zone);
            Node::Split {
                direction,
                ratio,
                first: Box::new(first_next),
                second: Box::new(second_next),
            }
        }
    }
}

/// Divide a raiz inteira, usado ao mover uma aba para outra.
pub fn split_root(root: Node, incoming: Node, zone: SplitZone) -> Node {
    split(incoming, root, zone)
}

/// Remove um painel e reaproveita o irmão, mantendo a árvore enxuta.
pub fn remove(node: Node, pane: u64) -> Option<Node> {
    match node {
        Node::Pane(id) => (id != pane).then_some(Node::Pane(id)),
        Node::Split {
            direction,
            ratio,
            first,
            second,
        } => {
            let first = remove(*first, pane);
            let second = remove(*second, pane);
            match (first, second) {
                (None, None) => None,
                (None, Some(second)) => Some(second),
                (Some(first), None) => Some(first),
                (Some(first), Some(second)) => Some(Node::Split {
                    direction,
                    ratio,
                    first: Box::new(first),
                    second: Box::new(second),
                }),
            }
        }
    }
}

/// Retângulos normalizados (0 a 1) de cada painel. Frações limitadas a 5%–95%.
pub fn rects(node: &Node) -> Vec<(u64, Rect)> {
    let mut out = Vec::new();
    walk(
        node,
        Rect {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        },
        &mut out,
    );
    out
}

fn walk(node: &Node, rect: Rect, out: &mut Vec<(u64, Rect)>) {
    match node {
        Node::Pane(id) => out.push((*id, rect)),
        Node::Split {
            direction,
            ratio,
            first,
            second,
        } => {
            let ratio = ratio.clamp(0.05, 0.95);
            match direction {
                Direction::Row => {
                    let w = rect.width * ratio;
                    walk(first, Rect { width: w, ..rect }, out);
                    walk(
                        second,
                        Rect {
                            x: rect.x + w,
                            width: rect.width - w,
                            ..rect
                        },
                        out,
                    );
                }
                Direction::Column => {
                    let h = rect.height * ratio;
                    walk(first, Rect { height: h, ..rect }, out);
                    walk(
                        second,
                        Rect {
                            y: rect.y + h,
                            height: rect.height - h,
                            ..rect
                        },
                        out,
                    );
                }
            }
        }
    }
}

/// Ajusta a fração da divisão que contém `path` (lista de 0/1 do caminho raiz→nó).
pub fn set_ratio_at(node: &mut Node, path: &[u8], ratio: f32) {
    if let Node::Split {
        ratio: current,
        first,
        second,
        ..
    } = node
    {
        match path.split_first() {
            None => *current = ratio.clamp(0.05, 0.95),
            Some((0, rest)) => set_ratio_at(first, rest, ratio),
            Some((_, rest)) => set_ratio_at(second, rest, ratio),
        }
    }
}

/// Caminhos (0 = primeiro filho, 1 = segundo) de cada divisão, com a direção.
pub fn splits(node: &Node) -> Vec<(Vec<u8>, Direction)> {
    let mut out = Vec::new();
    collect_splits(node, &mut Vec::new(), &mut out);
    out
}

fn collect_splits(node: &Node, path: &mut Vec<u8>, out: &mut Vec<(Vec<u8>, Direction)>) {
    if let Node::Split {
        direction,
        first,
        second,
        ..
    } = node
    {
        out.push((path.clone(), *direction));
        path.push(0);
        collect_splits(first, path, out);
        path.pop();
        path.push(1);
        collect_splits(second, path, out);
        path.pop();
    }
}

/// Direção e ratio atual de uma divisão identificada pelo caminho.
pub fn ratio_at(node: &Node, path: &[u8]) -> Option<f32> {
    match node {
        Node::Pane(_) => None,
        Node::Split {
            ratio,
            first,
            second,
            ..
        } => match path.split_first() {
            None => Some(*ratio),
            Some((0, rest)) => ratio_at(first, rest),
            Some((_, rest)) => ratio_at(second, rest),
        },
    }
}
