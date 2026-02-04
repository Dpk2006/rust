//! Graph Implementations and Algorithms

use std::collections::{HashMap, HashSet, VecDeque};

/// Graph using adjacency list
#[derive(Debug)]
pub struct Graph {
    adj_list: HashMap<usize, Vec<usize>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            adj_list: HashMap::new(),
        }
    }
    
    pub fn add_edge(&mut self, from: usize, to: usize) {
        self.adj_list.entry(from).or_insert(Vec::new()).push(to);
    }
    
    /// Depth-First Search
    pub fn dfs(&self, start: usize) -> Vec<usize> {
        let mut visited = HashSet::new();
        let mut result = Vec::new();
        self.dfs_helper(start, &mut visited, &mut result);
        result
    }
    
    fn dfs_helper(&self, node: usize, visited: &mut HashSet<usize>, result: &mut Vec<usize>) {
        if visited.contains(&node) {
            return;
        }
        
        visited.insert(node);
        result.push(node);
        
        if let Some(neighbors) = self.adj_list.get(&node) {
            for &neighbor in neighbors {
                self.dfs_helper(neighbor, visited, result);
            }
        }
    }
    
    /// Breadth-First Search
    pub fn bfs(&self, start: usize) -> Vec<usize> {
        let mut visited = HashSet::new();
        let mut result = Vec::new();
        let mut queue = VecDeque::new();
        
        queue.push_back(start);
        visited.insert(start);
        
        while let Some(node) = queue.pop_front() {
            result.push(node);
            
            if let Some(neighbors) = self.adj_list.get(&node) {
                for &neighbor in neighbors {
                    if !visited.contains(&neighbor) {
                        visited.insert(neighbor);
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        
        result
    }
    
    /// Check if path exists between two nodes
    pub fn has_path(&self, from: usize, to: usize) -> bool {
        let mut visited = HashSet::new();
        self.has_path_helper(from, to, &mut visited)
    }
    
    fn has_path_helper(&self, current: usize, target: usize, visited: &mut HashSet<usize>) -> bool {
        if current == target {
            return true;
        }
        
        if visited.contains(&current) {
            return false;
        }
        
        visited.insert(current);
        
        if let Some(neighbors) = self.adj_list.get(&current) {
            for &neighbor in neighbors {
                if self.has_path_helper(neighbor, target, visited) {
                    return true;
                }
            }
        }
        
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dfs() {
        let mut graph = Graph::new();
        graph.add_edge(0, 1);
        graph.add_edge(0, 2);
        graph.add_edge(1, 3);
        graph.add_edge(2, 4);
        
        let result = graph.dfs(0);
        assert_eq!(result.len(), 5);
        assert_eq!(result[0], 0);
    }
    
    #[test]
    fn test_bfs() {
        let mut graph = Graph::new();
        graph.add_edge(0, 1);
        graph.add_edge(0, 2);
        graph.add_edge(1, 3);
        graph.add_edge(2, 4);
        
        let result = graph.bfs(0);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    }
    
    #[test]
    fn test_has_path() {
        let mut graph = Graph::new();
        graph.add_edge(0, 1);
        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        
        assert!(graph.has_path(0, 3));
        assert!(!graph.has_path(3, 0));
    }
}
