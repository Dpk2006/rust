# Graphs - Solutions

## Problem 1: Number of Islands

```rust
pub fn num_islands(grid: &mut Vec<Vec<char>>) -> i32 {
    if grid.is_empty() {
        return 0;
    }
    
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut count = 0;
    
    for i in 0..rows {
        for j in 0..cols {
            if grid[i][j] == '1' {
                dfs_mark(grid, i, j);
                count += 1;
            }
        }
    }
    
    count
}

fn dfs_mark(grid: &mut Vec<Vec<char>>, i: usize, j: usize) {
    if i >= grid.len() || j >= grid[0].len() || grid[i][j] != '1' {
        return;
    }
    
    grid[i][j] = '0';  // Mark as visited
    
    // Check 4 directions
    if i > 0 { dfs_mark(grid, i - 1, j); }
    dfs_mark(grid, i + 1, j);
    if j > 0 { dfs_mark(grid, i, j - 1); }
    dfs_mark(grid, i, j + 1);
}
```

**Time:** O(m * n)  
**Space:** O(m * n) recursion

---

## Problem 2: Is Graph Bipartite?

```rust
use std::collections::{HashMap, VecDeque};

pub fn is_bipartite(graph: &Vec<Vec<usize>>) -> bool {
    let n = graph.len();
    let mut colors = HashMap::new();
    
    for start in 0..n {
        if colors.contains_key(&start) {
            continue;
        }
        
        let mut queue = VecDeque::new();
        queue.push_back(start);
        colors.insert(start, 0);
        
        while let Some(node) = queue.pop_front() {
            let node_color = colors[&node];
            
            for &neighbor in &graph[node] {
                if let Some(&neighbor_color) = colors.get(&neighbor) {
                    if neighbor_color == node_color {
                        return false;
                    }
                } else {
                    colors.insert(neighbor, 1 - node_color);
                    queue.push_back(neighbor);
                }
            }
        }
    }
    
    true
}
```

**Time:** O(V + E)  
**Space:** O(V)

---

## Problem 4: Course Schedule (Cycle Detection)

```rust
use std::collections::HashMap;

pub fn can_finish(num_courses: usize, prerequisites: &[(usize, usize)]) -> bool {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();
    
    for &(course, prereq) in prerequisites {
        graph.entry(prereq).or_insert(Vec::new()).push(course);
    }
    
    let mut state = vec![0; num_courses];  // 0: unvisited, 1: visiting, 2: visited
    
    for i in 0..num_courses {
        if !dfs_cycle(&graph, i, &mut state) {
            return false;
        }
    }
    
    true
}

fn dfs_cycle(graph: &HashMap<usize, Vec<usize>>, node: usize, state: &mut [i32]) -> bool {
    if state[node] == 1 {
        return false;  // Cycle detected
    }
    if state[node] == 2 {
        return true;   // Already visited
    }
    
    state[node] = 1;  // Mark as visiting
    
    if let Some(neighbors) = graph.get(&node) {
        for &neighbor in neighbors {
            if !dfs_cycle(graph, neighbor, state) {
                return false;
            }
        }
    }
    
    state[node] = 2;  // Mark as visited
    true
}
```

**Time:** O(V + E)  
**Space:** O(V + E)

---

## Problem 5: All Paths From Source to Target

```rust
pub fn all_paths(graph: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let mut result = Vec::new();
    let mut path = vec![0];
    let target = graph.len() - 1;
    
    dfs_paths(graph, 0, target, &mut path, &mut result);
    result
}

fn dfs_paths(
    graph: &Vec<Vec<usize>>,
    node: usize,
    target: usize,
    path: &mut Vec<usize>,
    result: &mut Vec<Vec<usize>>
) {
    if node == target {
        result.push(path.clone());
        return;
    }
    
    for &neighbor in &graph[node] {
        path.push(neighbor);
        dfs_paths(graph, neighbor, target, path, result);
        path.pop();  // Backtrack
    }
}
```

**Time:** O(2^V * V)  
**Space:** O(V)

---

## Problem 7: Network Delay Time (Dijkstra)

```rust
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Reverse;

pub fn network_delay_time(times: &[(usize, usize, i32)], n: usize, k: usize) -> i32 {
    let mut graph: HashMap<usize, Vec<(usize, i32)>> = HashMap::new();
    
    for &(from, to, time) in times {
        graph.entry(from).or_insert(Vec::new()).push((to, time));
    }
    
    let mut dist = vec![i32::MAX; n + 1];
    dist[k] = 0;
    
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0, k)));
    
    while let Some(Reverse((d, node))) = heap.pop() {
        if d > dist[node] {
            continue;
        }
        
        if let Some(neighbors) = graph.get(&node) {
            for &(neighbor, time) in neighbors {
                let new_dist = d + time;
                if new_dist < dist[neighbor] {
                    dist[neighbor] = new_dist;
                    heap.push(Reverse((new_dist, neighbor)));
                }
            }
        }
    }
    
    let max_dist = dist[1..].iter().max().unwrap();
    if *max_dist == i32::MAX {
        -1
    } else {
        *max_dist
    }
}
```

**Time:** O(E log V)  
**Space:** O(V + E)

---

## Conceptual Answers

### DFS vs BFS
- **DFS:** Path finding, cycle detection, topological sort
- **BFS:** Shortest path (unweighted), level-order traversal

### Cycle Detection
- **Undirected:** Track parent, if visited and not parent → cycle
- **Directed:** Use 3 states (unvisited, visiting, visited)

### Topological Sort
- Only possible for Directed Acyclic Graphs (DAGs)
- No cycles allowed

---

## 🧪 Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_num_islands() {
        let mut grid = vec![
            vec!['1', '1', '0', '0', '0'],
            vec!['1', '1', '0', '0', '0'],
            vec!['0', '0', '1', '0', '0'],
            vec!['0', '0', '0', '1', '1'],
        ];
        assert_eq!(num_islands(&mut grid), 3);
    }
    
    #[test]
    fn test_bipartite() {
        let graph = vec![vec![1, 3], vec![0, 2], vec![1, 3], vec![0, 2]];
        assert_eq!(is_bipartite(&graph), true);
    }
}
```
