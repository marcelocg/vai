pub fn find(grid: &[Vec<i32>], target: i32) -> Option<(usize, usize)> {
    let mut found = None;
    'rows: for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell < 0 {
                continue 'rows;
            }
            if *cell == target {
                found = Some((i, j));
                break 'rows;
            }
        }
    }
    found
}
