# Graphs - Practice Problems (Unsolved)

## Easy (1-5)

### 1. Number of Islands
Count connected components of 1's in grid.
```rust
fn num_islands(grid: Vec<Vec<char>>) -> i32 {
    // DFS or BFS to mark visited
}
```

### 2. Find if Path Exists in Graph
Check if path exists between two nodes.

### 3. Find the Town Judge
Find node with in-degree n-1, out-degree 0.

### 4. Find Center of Star Graph
The center node.

### 5. All Paths From Source to Target
Find all paths in DAG.

## Medium (6-15)

### 6. Clone Graph
Deep copy a graph.

### 7. Course Schedule (Cycle Detection)
Can finish all courses? (detect cycle in directed graph)
```rust
fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
    // Topological sort or DFS cycle detection
}
```

### 8. Course Schedule II
Return valid course order (topological sort).

### 9. Pacific Atlantic Water Flow
Cells that can flow to both oceans.

### 10. Number of Provinces
Count connected components.

### 11. Surrounded Regions
Capture regions surrounded by 'X'.

### 12. Snakes and Ladders
Minimum moves to reach end (BFS).

### 13. Minimum Height Trees
Find roots of minimum height trees.

### 14. Network Delay Time
Shortest time for signal to reach all nodes (Dijkstra).

### 15. Cheapest Flights Within K Stops
Modified Dijkstra with stops constraint.

## Hard (16-20)

### 16. Word Ladder
Minimum transformations from begin to end word (BFS).

### 17. Alien Dictionary
Find order of characters in alien language (topological sort).

### 18. Critical Connections (Bridges)
Find edges whose removal disconnects graph (Tarjan's).

### 19. Reconstruct Itinerary
Find valid itinerary using all tickets (Hierholzer's for Eulerian path).

### 20. Minimum Cost to Connect All Points
Minimum spanning tree (Prim's or Kruskal's).

---
**Algorithms in `THEORY.md`, Solutions in `SOLUTIONS.md`**
