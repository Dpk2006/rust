# Graph Algorithms - DSA Module

## 📚 What You'll Learn

- Graph representations
- Depth-First Search (DFS)
- Breadth-First Search (BFS)
- Path finding
- Graph traversal patterns

---

## 🎯 Graph Representation

**Adjacency List** (our implementation):
```rust
let mut graph = Graph::new();
graph.add_edge(0, 1);
graph.add_edge(0, 2);
graph.add_edge(1, 3);
```

**Advantages:**
- Space efficient: O(V + E)
- Fast neighbor iteration
- Best for sparse graphs

---

## 🔍 Depth-First Search (DFS)

**Strategy:** Go deep before going wide

**Time:** O(V + E)  
**Space:** O(V)

**Applications:**
- Topological sorting
- Cycle detection
- Path finding
- Connected components

**Example:**
```rust
let result = graph.dfs(0);
// Visits nodes depth-first
```

---

## 🌊 Breadth-First Search (BFS)

**Strategy:** Visit level by level

**Time:** O(V + E)  
**Space:** O(V)

**Applications:**
- Shortest path (unweighted)
- Level-order traversal
- Peer-to-peer networks
- Web crawlers

**Example:**
```rust
let result = graph.bfs(0);
// Visits nodes level-by-level
```

---

## 🛤️ Path Finding

```rust
if graph.has_path(0, 5) {
    println!("Path exists!");
}
```

---

## 🧪 Run Tests
```bash
cargo test
```

---

## 💡 Advanced Topics (To Implement)

1. **Dijkstra's Algorithm** - Shortest path with weights
2. **A* Algorithm** - Heuristic path finding
3. **Topological Sort** - DAG ordering
4. **Minimum Spanning Tree** - Prim's, Kruskal's
5. **Strongly Connected Components** - Tarjan's, Kosaraju's

---

**Next:** Check [Dynamic Programming Module](../dynamic_programming/)
