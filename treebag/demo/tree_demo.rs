use treebag::Tree;

fn main() {
    println!("=== Tree 使用示例 ===\n");

    basic_usage();
    println!();

    advanced_usage();
    println!();

    path_operations();
    println!();

    item_operations();
}

fn basic_usage() {
    println!("--- 基本使用 ---");

    let mut tree = Tree::new("tags");

    println!("1. 创建空树");
    tree.print();
    println!();

    println!("2. 添加数据项");
    tree.add_item(&1, &["work".to_string()]);
    tree.add_item(&2, &["work/project".to_string()]);
    tree.add_item(&3, &["personal".to_string()]);
    tree.print();
    println!();

    println!("3. 查询所有包含数据项的路径");
    let paths = tree.list_paths();
    for path in &paths {
        println!("  - {}", path);
    }
    println!();

    println!("4. 查询指定路径的数据项");
    let items = tree.get_items("work").unwrap();
    println!("  work 路径下的数据项: {:?}", items);
}

fn advanced_usage() {
    println!("--- 高级使用 ---");

    let mut tree = Tree::new("tags");

    println!("1. 添加多个数据项到多个路径");
    tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);
    tree.add_item(&2, &["work".to_string(), "important".to_string()]);
    tree.add_item(&3, &["work/project".to_string()]);
    tree.print();
    println!();

    println!("2. 查询包含特定数据项的所有路径");
    let paths = tree.get_item_paths(&1);
    println!("  数据项 1 所在的路径:");
    for path in &paths {
        println!("    - {}", path);
    }
    println!();

    println!("3. 更新数据项路径");
    tree.move_item(&1, &["urgent".to_string()], &["critical".to_string()]);
    let paths = tree.get_item_paths(&1);
    println!("  更新后数据项 1 所在的路径:");
    for path in &paths {
        println!("    - {}", path);
    }
    tree.print();
}

fn path_operations() {
    println!("--- 路径操作 ---");

    let mut tree = Tree::new("tags");

    println!("1. 初始树结构");
    tree.add_item(&1, &["work/project".to_string()]);
    tree.add_item(&2, &["work/task".to_string()]);
    tree.add_item(&3, &["personal".to_string()]);
    tree.print();
    println!();

    println!("2. 重命名路径: work -> job");
    tree.move_path("work", "job").unwrap();
    tree.print();
    println!();

    println!("3. 合并路径: job -> personal");
    tree.move_path("job", "personal").unwrap();
    tree.print();
    println!();

    println!("4. 查询合并后的数据项");
    let items = tree.get_items("personal").unwrap();
    println!("  personal 路径下的数据项: {:?}", items);
}

fn item_operations() {
    println!("--- 数据项操作 ---");

    let mut tree = Tree::new("tags");

    println!("1. 添加数据项");
    tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);
    tree.add_item(&2, &["work".to_string()]);
    tree.add_item(&3, &["urgent".to_string()]);
    tree.print();
    println!();

    println!("2. 删除数据项");
    tree.delete_item(&1, &["work".to_string()]);
    tree.print();
    println!();

    println!("3. 查询数据项路径");
    let paths = tree.get_item_paths(&1);
    println!("  数据项 1 的路径: {:?}", paths);
    println!();

    println!("4. 查询路径数据项");
    let work_items = tree.get_items("work").unwrap();
    println!("  work 路径的数据项: {:?}", work_items);
    let urgent_items = tree.get_items("urgent").unwrap();
    println!("  urgent 路径的数据项: {:?}", urgent_items);
}
