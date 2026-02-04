# Graphs - Practice Problems

## 🎯 Basic Problems (1-5)

### Problem 1: Number of Islands
**Difficulty:** Medium  
**Time Complexity:** O(V + E)

**Problem:**
Count number of islands in 2D grid (1 = land, 0 = water).

**Example:**
```
Input:
1 1 0 0 0
1 1 0 0 0
0 0 1 0 0
0 0 0 1 1

Output: 3
```

**Hints:**
- DFS or BFS from each unvisited land cell
- Mark visited cells

---

### Problem 2: Is Graph Bipartite?
**Difficulty:** Medium  
**Time Complexity:** O(V + E)

**Problem:**
Check if graph can be colored with 2 colors (no adjacent same color).

**Hints:**
- BFS/DFS with 2 colors
- If neighbor has same color, not bipartite

---

### Problem 3: Clone Graph
**Difficulty:** Medium  
**Time Complexity:** O(V + E)

**Problem:**
Create a deep copy of a graph.

**Hints:**
- Use HashMap to track old → new node mapping
- DFS/BFS to traverse

---

### Problem 4: Course Schedule (Cycle Detection)
**Difficulty:** Medium  
**Time Complexity:** O(V + E)

**Problem:**
Given prerequisites, can you finish all courses?

**Example:**
```
Input: numCourses = 2, prerequisites = [[1,0]]
Output: true (take 0 then 1)
```

**Hints:**
- Detect cycle in directed graph
- Use DFS with states: unvisited, visiting, visited

---

### Problem 5: All Paths From Source to Target
**Difficulty:** Medium  
**Time Complexity:** O(2^V)

**Problem:**
Find all paths from node 0 to node n-1.

**Hints:**
- DFS with backtracking
- Keep track of current path

---

## 🔥 Medium Problems (6-10)

### Problem 6: Shortest Path in Binary Matrix
**Difficulty:** Medium  
**Time Complexity:** O(n²)

**Problem:**
Find shortest path from top-left to bottom-right in binary matrix.

**Hints:**
- BFS (level-order traversal)
- Track distance

---

### Problem 7: Network Delay Time
**Difficulty:** Medium  
**Time Complexity:** O(E log V)

**Problem:**
Time for signal to reach all nodes from given node.

**Hints:**
- Dijkstra's algorithm
- Priority queue with distances

---

### Problem 8: Cheapest Flights Within K Stops
**Difficulty:** Medium  
**Time Complexity:** O(E * K)

**Problem:**
Find cheapest flight with at most K stops.

**Hints:**
- Modified Dijkstra
- Track stops count

---

### Problem 9: Word Ladder
**Difficulty:** Hard  
**Time Complexity:** O(M² * N)

**Problem:**
Shortest transformation sequence from beginWord to endWord.

**Example:**
```
Input: beginWord = "hit", endWord = "cog"
wordList = ["hot","dot","dog","lot","log","cog"]
Output: 5 (hit -> hot -> dot -> dog -> cog)
```

**Hints:**
- BFS
- Each word is a node
- Edge exists if words differ by 1 letter

---

### Problem 10: Alien Dictionary
**Difficulty:** Hard  
**Time Complexity:** O(C) where C is total chars

**Problem:**
Derive order of letters from sorted alien dictionary.

**Hints:**
- Build directed graph from word order
- Topological sort

---

## 💪 Advanced Problems (11-15)

### Problem 11: Critical Connections (Bridges)
**Difficulty:** Hard  
**Time Complexity:** O(V + E)

**Problem:**
Find all edges whose removal increases connected components.

**Hints:**
- Tarjan's algorithm
- Track discovery time and low-link values

---

### Problem 12: Reconstruct Itinerary
**Difficulty:** Hard  
**Time Complexity:** O(E log E)

**Problem:**
Find valid flight itinerary using all tickets once.

**Hints:**
- Eulerian path
- DFS with sorted neighbors

---

### Problem 13: Minimize Malware Spread
**Difficulty:** Hard  
**Time Complexity:** O(V + E)

**Problem:**
Remove one infected node to minimize malware spread.

**Hints:**
- Union-Find or DFS
- Calculate component sizes

---

### Problem 14: Parallel Courses
**Difficulty:** Hard  
**Time Complexity:** O(V + E)

**Problem:**
Minimum semesters to complete all courses.

**Hints:**
- Topological sort with levels
- Track longest path in DAG

---

### Problem 15: Sliding Puzzle
**Difficulty:** Hard  
**Time Complexity:** O(6! * 6!)

**Problem:**
Solve 2x3 sliding puzzle to reach target state.

**Hints:**
- BFS on state space
- Each state is a node
- Use string representation for states

---

## 📝 Conceptual Questions

1. **DFS vs BFS:** When to use each?
2. **Directed vs Undirected:** Algorithm differences?
3. **Cycle Detection:** Different approaches for directed vs undirected?
4. **Shortest Path:** Why BFS works for unweighted, Dijkstra for weighted?
5. **Topological Sort:** When is it possible?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
