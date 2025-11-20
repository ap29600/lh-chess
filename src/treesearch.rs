use rand::prelude::*;
#[derive(PartialEq, PartialOrd, Debug)]
struct TotalCmp(f32);

impl std::cmp::Eq for TotalCmp {}
impl std::cmp::Ord for TotalCmp {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

#[derive(Clone)]
struct TreeSearchNode {
    mov: crate::board::Move,
    parent: Option<usize>,
    children: Option<std::ops::Range<usize>>,
    utility: f32,
    samples: usize,
}

pub struct TreeSearchData {
    board: crate::board::Board,
    nodes: Vec<TreeSearchNode>,
    num_roots: usize,
    samples: usize,
}

impl TreeSearchData {
    const IMPULSIVE_PLAY_DEPTH: usize = 5;

    pub fn from_position(board: crate::board::Board) -> Self {
        let moves = board.moves();
        let nodes = moves
            .into_iter()
            .map(|mov| { 
                TreeSearchNode{ mov, parent: None, children: None, utility: 0.0, samples: 0, }
            }).collect::<Vec<_>>();
        let samples = nodes.len();
        let num_roots = samples;
        Self{ board, nodes, num_roots, samples }
    }

    pub fn extract_move(&self) -> Option<crate::board::Move> {
        self.nodes[0..self.num_roots].iter().max_by_key(|node| TotalCmp(node.utility / (node.samples as f32 + f32::EPSILON))).map(|node| node.mov)
    }

    fn ucb(&self, node_idx: usize) -> TotalCmp {
        let node = &self.nodes[node_idx];
        let w = node.utility;
        let n = node.samples;
        let np = node.parent.map(|parent| self.nodes[parent].samples).unwrap_or(self.samples);
        // [https://en.wikipedia.org/wiki/Monte_Carlo_tree_search]
        let exploit = if n > 0 { w / n as f32 } else { f32::INFINITY };
        let explore = if n > 0 { (2.0 * (np as f32).ln() / n as f32).sqrt() } else { f32::INFINITY };
        TotalCmp(explore + exploit)
    }

    fn expand_node(&mut self) -> (crate::board::Board, usize) {
        let mut board = self.board;
        let mut range = Some(0..self.num_roots);
        let mut node_idx = 0;
        while let Some(r) = range {
            let Some(next_node_idx) = r.into_iter().max_by_key(|i| self.ucb(*i)) else {
                return (board, node_idx);
            };
            range = self.nodes[next_node_idx].children.clone();
            board.apply_move(self.nodes[next_node_idx].mov);
            board.flip_player();
            node_idx = next_node_idx;
        }
        let moves: Vec<_> = board.moves().into_iter().collect();
        let count = moves.len();
        let range_start = self.nodes.len();
        let range = range_start .. range_start + count;
        self.nodes.extend(moves.iter().map(|&mov| {
            TreeSearchNode{ 
                mov,
                parent: Some(node_idx),
                children: None,
                utility: 0.0,
                samples: 0
            }
        }));
        self.nodes[node_idx].children = Some(range.clone());
        if !range.is_empty() {
            node_idx = thread_rng().gen_range(range);
            board.apply_move(self.nodes[node_idx].mov);
            board.flip_player();
        }
        (board, node_idx)
    }

    pub fn run_sample(&mut self) {
        let (mut board, node_idx) = self.expand_node();
        let mut parity = true;
        for _ in 0..Self::IMPULSIVE_PLAY_DEPTH {
            let responses = board.moves();
            if responses.is_empty() {
                break;
            }
            let choice = responses[thread_rng().gen_range(0..responses.len())];
            board.apply_move(choice);
            board.flip_player();
            parity = !parity;
        }
        let utility = match board.game_status() {
            crate::board::GameStatus::CheckMate => 0.0,
            crate::board::GameStatus::StaleMate => 0.5,
            crate::board::GameStatus::Ongoing => board.material_evaluation(),
        };
        assert!(utility >= 0.0);
        assert!(utility <= 1.0);
        std::iter::successors(Some(node_idx), |&node_idx| {
            let node = &mut self.nodes[node_idx];
            node.samples += 1;
            node.utility += if parity { 1.0 - utility } else { utility };
            parity = !parity;
            node.parent
        }).count();
        self.samples += 1;
    }
    
    pub fn report(&self) {
        println!("{} samples taken, assessment: {}", 
            self.samples, 
            self.nodes[0..self.num_roots]
                .iter()
                .map(|n| TotalCmp(n.utility / n.samples as f32))
                .max().unwrap().0);
    }

    pub fn think(&mut self, time_budget: std::time::Duration) {
        let start_time = std::time::Instant::now();
        while std::time::Instant::now().duration_since(start_time) < time_budget {
            for _ in 0..10 {
                self.run_sample()
            }
        }
    }
}
