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
/// claude wrote these tests
#[cfg(test)]
mod tests {
    use super::*;

    /// count the occupied sites in a lattice
    fn count_occupied(sites: &[Vec<bool>]) -> usize {
        let mut count = 0;
        for row in sites {
            for &site in row {
                if site {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn test_p0() {
        // ranf never returns 0, so p = 0 can never occupy a site
        let mut seed = 42;
        let sites = lattice(50, 0.0, &mut seed);
        assert_eq!(count_occupied(&sites), 0);
    }

    #[test]
    fn test_p1() {
        // ranf never returns 1, so p = 1 always occupies a site
        let mut seed = 42;
        let sites = lattice(50, 1.0, &mut seed);
        assert_eq!(count_occupied(&sites), 50 * 50);
    }

    #[test]
    fn test_p03() {
        // occupied fraction should be about p; standard error is about 4.6e-4
        // at n = 1000, so 3e-3 is roughly 6 sigma
        let n = 1000;
        let p = 0.3;
        let mut seed = 42;
        let sites = lattice(n, p, &mut seed);
        let fraction = count_occupied(&sites) as f64 / (n * n) as f64;
        assert!((fraction - p).abs() < 3e-3, "fraction was {fraction}");
    }

    #[test]
    fn test_same_seed_same_lattice() {
        let mut seed_a = 42;
        let mut seed_b = 42;
        let a = lattice(30, 0.5, &mut seed_a);
        let b = lattice(30, 0.5, &mut seed_b);
        assert_eq!(a, b);
    }

    #[test]
    fn test_continued_seed_gives_new_lattice() {
        // the seed is advanced in place, so a second call differs from the first
        let mut seed = 42;
        let a = lattice(30, 0.5, &mut seed);
        let b = lattice(30, 0.5, &mut seed);
        assert_ne!(a, b);
    }

    #[test]
    fn test_labels_u_shape_is_one_cluster() {
        // a U shape: the two arms only meet along the bottom row
        let sites = vec![
            vec![true, false, true],
            vec![true, false, true],
            vec![true, true, true],
        ];
        let (labels, num_clusters) = label_clusters(&sites);
        assert_eq!(num_clusters, 1);
        for i in 0..3 {
            for j in 0..3 {
                if sites[i][j] {
                    assert_eq!(labels[i][j], 1, "site ({i}, {j})");
                } else {
                    assert_eq!(labels[i][j], 0, "site ({i}, {j})");
                }
            }
        }
    }

    #[test]
    fn test_labels_diagonal_sites_are_not_connected() {
        // only up/down/left/right neighbours count
        let sites = vec![
            vec![true, false],
            vec![false, true],
        ];
        let (labels, num_clusters) = label_clusters(&sites);
        assert_eq!(num_clusters, 2);
        assert_ne!(labels[0][0], labels[1][1]);
    }

    #[test]
    fn test_labels_empty_and_full() {
        let empty = vec![vec![false; 10]; 10];
        let (labels, num_clusters) = label_clusters(&empty);
        assert_eq!(num_clusters, 0);
        assert!(labels.iter().all(|row| row.iter().all(|&l| l == 0)));

        let full = vec![vec![true; 10]; 10];
        let (labels, num_clusters) = label_clusters(&full);
        assert_eq!(num_clusters, 1);
        assert!(labels.iter().all(|row| row.iter().all(|&l| l == 1)));
    }

    #[test]
    fn test_labels_are_consistent_on_random_lattice() {
        let n = 50;
        let mut seed = 42;
        let sites = lattice(n, 0.6, &mut seed);
        let (labels, num_clusters) = label_clusters(&sites);

        for i in 0..n {
            for j in 0..n {
                // labelled exactly where occupied, and within 1..=num_clusters
                if sites[i][j] {
                    assert!(labels[i][j] >= 1 && labels[i][j] <= num_clusters);
                } else {
                    assert_eq!(labels[i][j], 0);
                }
                // occupied neighbours (right and down) must share a label
                if sites[i][j] && j + 1 < n && sites[i][j + 1] {
                    assert_eq!(labels[i][j], labels[i][j + 1], "({i}, {j}) and right");
                }
                if sites[i][j] && i + 1 < n && sites[i + 1][j] {
                    assert_eq!(labels[i][j], labels[i + 1][j], "({i}, {j}) and below");
                }
            }
        }
    }
}