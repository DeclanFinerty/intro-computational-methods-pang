//! compute 2D percolation lattice example

use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::Command;

use super::uniform::ranf;


fn lattice(n: usize, p: f64, seed: &mut i32) -> Vec<Vec<bool>> {
    let mut array = vec![vec![false; n]; n];
    for i in 0..n {
        for j in 0..n {
            if p > ranf(seed) { array[i][j] = true }
        }
    }
    return array;
}

fn label_clusters(sites: &[Vec<bool>]) -> (Vec<Vec<usize>>, usize) {
    let n = sites.len();
    let mut labels = vec![vec![0; n]; n]; 

    let mut next_label: usize = 1;
    let mut stack : Vec<(usize, usize)> = Vec::new();

    for i in 0..n {
        for j in 0..n {
            if sites[i][j] && labels[i][j] == 0 {
                labels[i][j] = next_label;
                stack.push((i, j));

                // while there are still sites with neighbours to check (in the stack), pop a site and check neighbours
                while let Some((r, c)) = stack.pop() {
                    // push and name if occupied neighbour without cluster
                    // define bounds for r,c
                    
                    // check up
                    if r > 0 && labels[r - 1][c] == 0 && sites[r - 1][c]  { 
                        labels[r - 1][c] = next_label;
                        stack.push((r - 1, c));
                     }
                    // check down
                    if (r + 1 < n) && labels[r + 1][c] == 0 && sites[r + 1][c]  { 
                        labels[r + 1][c] = next_label;
                        stack.push((r + 1, c));
                     }

                     // check left
                    if c > 0 && labels[r][c - 1] == 0 && sites[r][c - 1]  { 
                        labels[r][c - 1] = next_label;
                        stack.push((r, c - 1));
                     }
                    // check right
                    if (c + 1 < n) && labels[r][c + 1] == 0 && sites[r][c + 1]  { 
                        labels[r][c + 1] = next_label;
                        stack.push((r, c + 1));
                     }

                }

                next_label += 1;  

            }
        }
    }

    return (labels, next_label - 1)
}

fn write_grid(labels: &Vec<Vec<usize>>, p: f64, seed: i32) -> PathBuf {
    let n = labels.len();
    let output_dir = PathBuf::from("data").join("percolation");
    create_dir_all(&output_dir).unwrap();
    let path = output_dir.join(format!("labels_{n}-{p}-{seed}.csv"));
    let file = File::create(&path).unwrap();
    let mut writer = BufWriter::new(file);
    for i in 0..n {
        for j in 0..n {
            write!(writer, "{}", labels[i][j]).unwrap();
            if j + 1 < n {
                write!(writer, ",").unwrap();
            }
        }
        writeln!(writer).unwrap();
    }
    return path
}


pub fn run(n: usize, p: f64, seed: i32) {
    let mut s = seed;

    let sites = lattice(n, p, &mut s);

    let (labels, num_clusters) = label_clusters(&sites);

    println!("there are {} clusters in the grid", num_clusters);

    let path = write_grid(&labels, p, seed);
    
    // call python plotting
    let status = Command::new("uv")
    .arg("run")
    .arg("scripts/percolation.py")
    .arg(&path)
    .status()
    .expect("Failed to run plotting script");

    assert!(status.success(), "Python plotting failed");


}


/// tests
#[cfg(test)]
mod tests {
    use super::*;
    
    
    #[test]
    fn test_p1() {
        
    }

    #[test]
    fn test_p0() {

    }

    #[test]
    fn test_p03() {
        // less than 1e-3
    }

    // span test

    // swep test


}