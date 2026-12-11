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

fn write_grid(grid: Vec<Vec<usize>>) {

}

pub fn run(n: usize, p: f64, seed: i32) {
    let mut s = seed;

    let sites = lattice(n, p, &mut s);
    let mut labels = vec![vec![0; n]; n]; 

    let mut size_count = 0;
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
                    

                }
                

            }





            if !lattice[i][j] {
                continue;
            } else if lattice[i][j] && lattice_labels[i][j] == 0 {
                next_label += 1;
                lattice_labels[i][j] = next_label;
            }
            // if i, j is occupied and already has a non-zero label, then check it's neighbours and give them the same label if they are occupied and no label only            
            lattice_labels[i - 1][j] = if lattice[i - 1][j] && lattice_labels[i - 1][j] == 0 && i > 0 { next_label } else { lattice_labels[i][j - 1] };
            lattice_labels[i + 1][j] = if lattice[i + 1][j] && lattice_labels[i + 1][j] == 0 && i < n - 1{ next_label} else { lattice_labels[i][j - 1] };
            lattice_labels[i][j - 1] = if lattice[i][j - 1] && lattice_labels[i][j - 1] == 0 && j > 0 { next_label } else { lattice_labels[i][j - 1] };
            lattice_labels[i][j + 1] = if lattice[i][j + 1] && lattice_labels[i][j + 1] == 0 && j < n - 1{ next_label} else { lattice_labels[i][j - 1] };
        }
    }

    // create directory
    let output_dir = PathBuf::from("data").join("lattice");
    create_dir_all(&output_dir).unwrap();
    // initialize file to write to
    let file = File::create(output_dir.join(format!("lattice_{n}-{p}-{seed}.csv"))).unwrap();
    let mut writer = BufWriter::new(file);
    // write lattice to csv
    for i in 0..n {
        writeln!(writer, "").unwrap();
    }


    
    // call python plotting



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