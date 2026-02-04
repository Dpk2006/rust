# Graph Algorithms Theory

## 📚 Overview
A graph G = (V, E) consists of vertices (nodes) and edges connecting them.

## 🔍 Types of Graphs

### By Direction
- **Undirected:** Edges have no direction (Facebook friends)
- **Directed (Digraph):** Edges have direction (Twitter follows)

### By Weights
- **Unweighted:** All edges equal
- **Weighted:** Edges have costs/distances

### By Connectivity
- **Connected:** Path exists between all vertex pairs
- **Disconnected:** Isolated components exist
- **Strongly Connected (directed):** Path exists in both directions

###Cycles
- **Acyclic:** No cycles (DAG = Directed Acyclic Graph)
- **Cyclic:** Contains cycles

## 🏗️ Representations

| Representation | Space | Add Edge | Check Edge | Iterate Neighbors |
|----------------|-------|----------|------------|-------------------|
| Adjacency List | O(V+E) | O(1) | O(degree) | O(degree) |
| Adjacency Matrix | O(V²) | O(1) | O(1) | O(V) |
| Edge List | O(E) | O(1) | O(E) | O(E) |

**Adjacency List (Most Common):**
```rust
use std::collections::HashMap;
type Graph = HashMap<i32, Vec<i32>>;
```

## ⏱️ Algorithm Complexity

| Algorithm | Time | Space | Use Case |
|-----------|------|-------|----------|
| DFS | O(V+E) | O(V) | Path finding, connectivity |
| BFS | O(V+E) | O(V) | Shortest path (unweighted) |
| Dijkstra | O((V+E) log V) | O(V) | Shortest path (weighted, non-negative) |
| Bellman-Ford | O(VE) | O(V) | Shortest path (negative weights) |
| Floyd-Warshall | O(V³) | O(V²) | All-pairs shortest paths |
| Prim's MST | O(E log V) | O(V+E) | Minimum spanning tree |
| Kruskal's MST | O(E log E) | O(V+E) | Minimum spanning tree |
| Topological Sort | O(V+E) | O(V) | DAG ordering |
| Tarjan's SCC | O(V+E) | O(V) | Strongly connected components |

## 🎯 Core Algorithms

### 1. Depth-First Search (DFS)
```rust
fn dfs(graph: &Graph, node: i32, visited: &mut HashSet<i32>) {
    visited.insert(node);
    
    if let Some(neighbors) = graph.get(&node) {
        for &neighbor in neighbors {
            if !visited.contains(&neighbor) {
                dfs(graph, neighbor, visited);
            }
        }
    }
}
```

**Applications:**
- Find connected components
- Detect cycles
- Topological sorting
- Path finding
- Maze solving

### 2. Breadth-First Search (BFS)
```rust
fn bfs(graph: &Graph, start: i32) -> HashMap<i32, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();
    
    queue.push_back((start, 0));
    distances.insert(start, 0);
    
    while let Some((node, dist)) = queue.pop_front() {
        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if !distances.contains_key(&neighbor) {
                    distances.insert(neighbor, dist + 1);
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }
    }
    distances
}
```

**Applications:**
- Shortest path (unweighted)
- Level-order traversal
- Web crawling
- Social network distance

### 3. Dijkstra's Algorithm
Shortest path from source to all vertices (non-negative weights).

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn dijkstra(graph: &WeightedGraph, start: i32) -> HashMap<i32, usize> {
    let mut distances = HashMap::new();
    let mut heap = BinaryHeap::new();
    
    heap.push(Reverse((0, start)));
    distances.insert(start, 0);
    
    while let Some(Reverse((dist, node))) = heap.pop() {
        if dist > *distances.get(&node).unwrap_or(&usize::MAX) {
            continue;
        }
        
        if let Some(neighbors) = graph.get(&node) {
            for &(neighbor, weight) in neighbors {
                let new_dist = dist + weight;
                if new_dist < *distances.get(&neighbor).unwrap_or(&usize::MAX) {
                    distances.insert(neighbor, new_dist);
                    heap.push(Reverse((new_dist, neighbor)));
                }
            }
        }
    }
    distances
}
```

### 4. Topological Sort (DFS-based)
```rust
fn topological_sort(graph: &Graph) -> Vec<i32> {
    let mut visited = HashSet::new();
    let mut stack = Vec::new();
    
    for &node in graph.keys() {
        if !visited.contains(&node) {
            dfs_topo(graph, node, &mut visited, &mut stack);
        }
    }
    
    stack.reverse();
    stack
}
```

## 🚀 When to Use

**DFS when:**
- Exploring all paths
- Backtracking problems
- Cycle detection
- Topological sorting

**BFS when:**
- Shortest path (unweighted)
- Level-order processing
- Minimum steps/distance

**Dijkstra when:**
- Weighted shortest path
- Non-negative weights
- Single source

**Bellman-Ford when:**
- Negative weight edges allowed
- Detect negative cycles

## 🌟 Real-World Applications
- **Social Networks:** Friend suggestions, influence
- **Maps:** Navigation, route planning
- **Web:** Page rank, crawling
- **Networks:** Routing protocols
- **AI:** Game trees, state space search
- **Dependencies:** Build systems, package managers

## Common Problems
1. Number of Islands
2. Clone Graph
3. Course Schedule (Cycle Detection)
4. Network Delay Time
5. Minimum Spanning Tree
6. Cheapest Flights Within K Stops
7. Word Ladder
8. Alien Dictionary
9. Critical Connections
10. Reconstruct Itinerary
