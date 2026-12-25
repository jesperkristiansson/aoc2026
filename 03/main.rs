use std::io;

type Grid = Vec<Vec<bool>>;

#[derive(Copy, Clone)]
struct Point{
    x: i32,
    y: i32,
}

fn rotate_right(x: i32, y: i32) -> (i32, i32){
    return (-y, x);
}

fn point_in_grid(p: Point, limits: (usize, usize)) -> bool{
    return p.x >= 0 && p.x < limits.0 as i32 && p.y >= 0 && p.y < limits.1 as i32;
}

fn is_tree_unsafe(p: Point, grid: &Grid) -> bool{
    return grid[p.y as usize][p.x as usize];
}

fn is_tree(p: Point, grid: &Grid) -> bool{
    let limits = (grid.len(), grid[0].len());
    return point_in_grid(p, limits) && is_tree_unsafe(p, grid);
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let lines = io::stdin().lines();
    let grid: Vec<Vec<bool>> = lines.map(|line| line.unwrap().chars().map(|charr| charr == '#').collect()).collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut points: Vec<Point> = Vec::new();

    for (r, row) in grid.iter().enumerate(){
        for (c, is_tree) in row.iter().enumerate(){
            if *is_tree{
                points.push(Point {x: c as i32, y: r as i32});
            }
        }
    }

    let mut count = 0;

    for (r, row) in grid.iter().enumerate(){
        for (c, is_tree) in row.iter().enumerate(){
            if *is_tree{
                for i in 1..{
                    let new_r = r + i;
                    let new_c = c + i;
                    if new_r >= rows || new_c >= cols{
                        break;
                    }

                    if grid[r][new_c] && grid[new_r][c] && grid[new_r][new_c]{
                        count += 1;
                    }
                }
            }
        }
    }

    println!("part 1: {}", count);

    count = 0;
    for (i, p1) in points.iter().enumerate(){
        for p2 in points.iter().skip(i+1){
            let diff_x: i32 = p2.x - p1.x;
            let diff_y: i32 = p2.y - p1.y;

            if !(diff_x > 0 && diff_y >= 0){
                continue;
            }

            let (rotated_diff_x, rotated_diff_y) = rotate_right(diff_x, diff_y);

            let p3 = Point{x: p1.x + rotated_diff_x, y: p1.y + rotated_diff_y};
            let p4 = Point{x: p2.x + rotated_diff_x, y: p2.y + rotated_diff_y};

            if !is_tree(p3, &grid) || !is_tree(p4, &grid){
                continue;
            }

            count += 1;
        }
    }

    println!("part 2: {}", count);

    return Ok(());
}
