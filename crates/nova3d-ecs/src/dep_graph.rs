//! Asset dependency graph (roadmap M5-77): a DAG that tracks which assets
//! depend on which, enabling topological load order and cycle detection.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct DepGraph {
    edges: HashMap<u32, Vec<u32>>,
    node_count: u32,
}

impl DepGraph {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_node(&mut self) -> u32 {
        let id = self.node_count;
        self.node_count += 1;
        id
    }
    pub fn add_edge(&mut self, from: u32, to: u32) {
        self.edges.entry(from).or_default().push(to);
    }
    /// Returns `true` if a cycle is reachable from `start`.
    pub fn has_cycle(&self) -> bool {
        let mut visited = vec![false; self.node_count as usize];
        let mut stack = vec![false; self.node_count as usize];
        for n in 0..self.node_count {
            if !visited[n as usize] && self.dfs_cycle(n, &mut visited, &mut stack) {
                return true;
            }
        }
        false
    }
    fn dfs_cycle(&self, n: u32, visited: &mut [bool], stack: &mut [bool]) -> bool {
        let i = n as usize;
        if stack[i] {
            return true;
        }
        if visited[i] {
            return false;
        }
        visited[i] = true;
        stack[i] = true;
        if let Some(deps) = self.edges.get(&n) {
            for &d in deps {
                if self.dfs_cycle(d, visited, stack) {
                    return true;
                }
            }
        }
        stack[i] = false;
        false
    }
    /// Topological order (returns empty if cyclic).
    pub fn topo_sort(&self) -> Vec<u32> {
        if self.has_cycle() {
            return Vec::new();
        }
        let mut result = Vec::new();
        let mut visited = vec![false; self.node_count as usize];
        for n in 0..self.node_count {
            if !visited[n as usize] {
                self.dfs_topo(n, &mut visited, &mut result);
            }
        }
        result.reverse();
        result
    }
    fn dfs_topo(&self, n: u32, visited: &mut [bool], result: &mut Vec<u32>) {
        let i = n as usize;
        if visited[i] {
            return;
        }
        visited[i] = true;
        if let Some(deps) = self.edges.get(&n) {
            for &d in deps {
                self.dfs_topo(d, visited, result);
            }
        }
        result.push(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topo_order_no_cycle() {
        let mut g = DepGraph::new();
        let a = g.add_node();
        let b = g.add_node();
        let c = g.add_node();
        g.add_edge(a, b);
        g.add_edge(b, c);
        assert!(!g.has_cycle());
        let order = g.topo_sort();
        assert_eq!(order, vec![a, b, c]);
    }

    #[test]
    fn detects_cycle() {
        let mut g = DepGraph::new();
        let a = g.add_node();
        let b = g.add_node();
        g.add_edge(a, b);
        g.add_edge(b, a);
        assert!(g.has_cycle());
        assert!(g.topo_sort().is_empty());
    }
}
