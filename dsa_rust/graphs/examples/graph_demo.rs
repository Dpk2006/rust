// Graph DFS and BFS Demo
use graphs::Graph;

fn main() {
    println!("=== Graph Traversal Demo ===\n");
    
    let mut graph = Graph::new();
    
    // Build graph
    println!("Building graph:");
    println!("  0 -> 1, 2");
    println!("  1 -> 3");
    println!("  2 -> 4");
    println!("  3 -> 5");
    println!("  4 -> 5");
    
    graph.add_edge(0, 1);
    graph.add_edge(0, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 4);
    graph.add_edge(3, 5);
    graph.add_edge(4, 5);
    
    println!("\nGraph structure:");
    println!("      0");
    println!("     / \\");
    println!("    1   2");
    println!("    |   |");
    println!("    3   4");
    println!("     \\ /");
    println!("      5");
    
    // DFS
    println!("\n🔍 Depth-First Search (DFS) from node 0:");
    let dfs_result = graph.dfs(0);
    println!("   Visited order: {:?}", dfs_result);
    println!("   (Goes deep before exploring siblings)");
    
    // BFS
    println!("\n🌊 Breadth-First Search (BFS) from node 0:");
    let bfs_result = graph.bfs(0);
    println!("   Visited order: {:?}", bfs_result);
    println!("   (Explores level by level)");
    
    // Path finding
    println!("\n🛤️  Path Finding:");
    let pairs = [(0, 5), (0, 3), (1, 4)];
    for (from, to) in pairs {
        let has_path = graph.has_path(from, to);
        println!("   Path from {} to {}? {}", from, to, 
                 if has_path { "✅ Yes" } else { "❌ No" });
    }
    
    println!("\n💡 DFS vs BFS:");
    println!("   DFS: Stack-based, good for path finding");
    println!("   BFS: Queue-based, finds shortest path");
    
    println!("\n✅ Choose based on your needs!");
}
