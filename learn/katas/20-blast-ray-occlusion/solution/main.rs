pub fn blast_cells(pillars: &[bool], crates: &[bool], w: usize, h: usize, r: usize, c: usize, range: usize) -> usize {
    let mut count = 1usize;
    for (dr, dc) in [(1_isize, 0_isize), (-1, 0), (0, 1), (0, -1)] {
        for step in 1..=range {
            let nr = r as isize + dr * step as isize;
            let nc = c as isize + dc * step as isize;
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                break;
            }
            let idx = (nr as usize) * w + (nc as usize);
            if pillars[idx] {
                break;
            }
            count += 1;
            if crates[idx] {
                break;
            }
        }
    }
    count
}

#[test]
fn stops_blast_rays_at_pillars_and_first_crate() {
    let w = 5;
    let h = 5;
    let mut pillars = [false; 25];
    let mut crates = [false; 25];
    // Origin (2, 2); pillar to east at (2, 3); crate to south at (3, 2); crate to west at (2, 0).
    pillars[2 * w + 3] = true;
    crates[3 * w + 2] = true;
    crates[2 * w] = true;
    // Origin(1) + N(2: 1,2 and 0,2) + S(1: 3,2 crate) + E(0: blocked by pillar) + W(2: 2,1 and 2,0 crate) = 6.
    assert_eq!(blast_cells(&pillars, &crates, w, h, 2, 2, 3), 6);
    assert_eq!(blast_cells(&pillars, &crates, w, h, 2, 2, 1), 4);
}
