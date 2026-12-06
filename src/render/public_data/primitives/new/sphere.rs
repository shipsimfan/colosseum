use crate::render::Vertex;
use alexandria::math::Vector3f;
use std::collections::BTreeMap;

/// Create a new icosphere primitive mesh
pub(in crate::render::public_data::primitives::new) fn sphere() -> (Vec<Vertex>, Vec<[u32; 3]>) {
    const PHI: f32 = 1.61803398875;
    const SUBDIVISIONS: usize = 4;

    let p0 = Vector3f::new(-1.0, PHI, 0.0).normalized();
    let p1 = Vector3f::new(1.0, PHI, 0.0).normalized();
    let p2 = Vector3f::new(-1.0, -PHI, 0.0).normalized();
    let p3 = Vector3f::new(1.0, -PHI, 0.0).normalized();
    let p4 = Vector3f::new(0.0, -1.0, PHI).normalized();
    let p5 = Vector3f::new(0.0, 1.0, PHI).normalized();
    let p6 = Vector3f::new(0.0, -1.0, -PHI).normalized();
    let p7 = Vector3f::new(0.0, 1.0, -PHI).normalized();
    let p8 = Vector3f::new(PHI, 0.0, -1.0).normalized();
    let p9 = Vector3f::new(PHI, 0.0, 1.0).normalized();
    let p10 = Vector3f::new(-PHI, 0.0, -1.0).normalized();
    let p11 = Vector3f::new(-PHI, 0.0, 1.0).normalized();

    let mut vertices = vec![
        sphere_vertex(p0),
        sphere_vertex(p1),
        sphere_vertex(p2),
        sphere_vertex(p3),
        sphere_vertex(p4),
        sphere_vertex(p5),
        sphere_vertex(p6),
        sphere_vertex(p7),
        sphere_vertex(p8),
        sphere_vertex(p9),
        sphere_vertex(p10),
        sphere_vertex(p11),
    ];

    let mut indices = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];

    let mut midpoint_cache = BTreeMap::new();

    for _ in 0..SUBDIVISIONS {
        let mut new_indices = Vec::with_capacity(indices.len() * 4);

        for [a, b, c] in indices {
            let ab = midpoint(a, b, &mut vertices, &mut midpoint_cache);
            let bc = midpoint(b, c, &mut vertices, &mut midpoint_cache);
            let ca = midpoint(c, a, &mut vertices, &mut midpoint_cache);

            new_indices.push([a, ab, ca]);
            new_indices.push([b, bc, ab]);
            new_indices.push([c, ca, bc]);
            new_indices.push([ab, bc, ca]);
        }

        indices = new_indices;
    }

    // Split triangles intersected by the longitude seam before assigning its two sides.
    let mut seam_indices = Vec::with_capacity(indices.len());
    let mut seam_cache = BTreeMap::new();
    for triangle in indices {
        let crosses_seam = (0..3).any(|corner| {
            let a = vertices[triangle[corner] as usize].position();
            let b = vertices[triangle[(corner + 1) % 3] as usize].position();
            if a.z * b.z >= 0.0 {
                return false;
            }
            let t = a.z / (a.z - b.z);
            a.x + (b.x - a.x) * t < 0.0
        });
        if !crosses_seam {
            seam_indices.push(triangle);
            continue;
        }

        for positive in [false, true] {
            let mut polygon = Vec::with_capacity(4);
            for corner in 0..3 {
                let a = triangle[corner];
                let b = triangle[(corner + 1) % 3];
                let az = vertices[a as usize].z();
                let bz = vertices[b as usize].z();
                if if positive { az >= 0.0 } else { az <= 0.0 } {
                    polygon.push(a);
                }
                if az * bz < 0.0 {
                    let key = (a.min(b), a.max(b));
                    let intersection = *seam_cache.entry(key).or_insert_with(|| {
                        let start = vertices[a as usize];
                        let end = vertices[b as usize];
                        let t = az / (az - bz);
                        let position = start.position() + (end.position() - start.position()) * t;
                        let v = start.v() + (end.v() - start.v()) * t;
                        let index = vertices.len() as u32;
                        vertices.push(Vertex::new(position, (255, 255, 255), (0.0, v), position));
                        index
                    });
                    polygon.push(intersection);
                }
            }
            for corner in 1..polygon.len() - 1 {
                seam_indices.push([polygon[0], polygon[corner], polygon[corner + 1]]);
            }
        }
    }

    let mut indices = seam_indices;
    for triangle in &mut indices {
        let seam_u = triangle
            .iter()
            .map(|&index| vertices[index as usize].z())
            .find(|z| z.abs() > 1e-6)
            .map(|z| if z > 0.0 { 1.0 } else { 0.0 });

        for index in triangle.iter_mut() {
            let mut vertex = vertices[*index as usize];
            if vertex.x() < 0.0 && vertex.z().abs() < 1e-6 {
                if let Some(u) = seam_u {
                    if vertex.u() != u {
                        vertex.set_u(u);
                        *index = vertices.len() as u32;
                        vertices.push(vertex);
                    }
                }
            }
        }

        // Longitude is undefined at a pole, so interpolate it per triangle.
        for corner in 0..3 {
            let mut vertex = vertices[triangle[corner] as usize];
            if vertex.x().abs() < 1e-6 && vertex.z().abs() < 1e-6 {
                let u = (vertices[triangle[(corner + 1) % 3] as usize].u()
                    + vertices[triangle[(corner + 2) % 3] as usize].u())
                    / 2.0;
                vertex.set_u(u);
                triangle[corner] = vertices.len() as u32;
                vertices.push(vertex);
            }
        }
    }

    (vertices, indices)
}

fn sphere_vertex(position: Vector3f) -> Vertex {
    let u = 0.5 + position.z.atan2(position.x) / std::f32::consts::TAU;
    let v = position.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
    Vertex::new(position, (255, 255, 255), (u, v), position)
}

/// Calculate the midpoint vertex between two vertices, caching the result to avoid duplicates
fn midpoint(
    a: u32,
    b: u32,
    vertices: &mut Vec<Vertex>,
    midpoint_cache: &mut BTreeMap<(u32, u32), u32>,
) -> u32 {
    let key = (a.min(b), a.max(b));
    if let Some(&midpoint_index) = midpoint_cache.get(&key) {
        return midpoint_index;
    }

    let v1 = vertices[a as usize].position();
    let v2 = vertices[b as usize].position();
    let mid = ((v1 + v2) / 2.0).normalized();

    let index = vertices.len() as u32;
    vertices.push(sphere_vertex(mid));
    midpoint_cache.insert(key, index);
    index
}

#[cfg(test)]
mod tests {
    use super::super::{cube, cylinder, plane, quad, sphere};

    #[test]
    fn primitives_have_white_vertices_and_valid_uvs() {
        for (vertices, indices) in [
            quad::quad(),
            plane::plane(),
            cube::cube(),
            cylinder::cylinder(),
            sphere::sphere(),
        ] {
            assert!(!vertices.is_empty());
            assert!(!indices.is_empty());
            for vertex in &vertices {
                assert_eq!((vertex.r(), vertex.g(), vertex.b()), (255, 255, 255));
                assert!((0.0..=1.0).contains(&vertex.u()));
                assert!((0.0..=1.0).contains(&vertex.v()));
            }
            for triangle in indices {
                assert!(
                    triangle
                        .iter()
                        .all(|&index| (index as usize) < vertices.len())
                );
            }
        }
    }

    #[test]
    fn planar_primitives_cover_the_texture() {
        let (quad, _) = quad::quad();
        let (plane, _) = plane::plane();
        for vertices in [&quad, &plane] {
            for (x, y, u, v) in [
                (-1.0, 1.0, 0.0, 0.0),
                (1.0, 1.0, 1.0, 0.0),
                (-1.0, -1.0, 0.0, 1.0),
                (1.0, -1.0, 1.0, 1.0),
            ] {
                let scale = if vertices.len() == 4 { 1.0 } else { 5.0 };
                assert!(vertices.iter().any(|vertex| {
                    vertex.x() == x * scale
                        && vertex.y() == y * scale
                        && vertex.u() == u
                        && vertex.v() == v
                }));
            }
        }
        let (cube, _) = cube::cube();
        for face in cube.chunks_exact(4) {
            assert_eq!(
                face.iter()
                    .map(|vertex| (vertex.u(), vertex.v()))
                    .collect::<Vec<_>>(),
                [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
            );
        }
    }

    #[test]
    fn curved_primitive_triangles_do_not_cross_the_uv_seam() {
        for (vertices, indices) in [cylinder::cylinder(), sphere::sphere()] {
            for triangle in indices {
                let us = triangle.map(|index| vertices[index as usize].u());
                let min = us.into_iter().fold(f32::INFINITY, f32::min);
                let max = us.into_iter().fold(f32::NEG_INFINITY, f32::max);
                assert!(max - min <= 0.5 + 1e-6, "UV seam crossed: {us:?}");
                let [a, b, c] = triangle.map(|index| vertices[index as usize].position());
                let ab = b - a;
                let ac = c - a;
                let cross = (
                    ab.y * ac.z - ab.z * ac.y,
                    ab.z * ac.x - ab.x * ac.z,
                    ab.x * ac.y - ab.y * ac.x,
                );
                assert!(cross.0 * cross.0 + cross.1 * cross.1 + cross.2 * cross.2 > 1e-12);
            }
        }
    }

    #[test]
    fn cylinder_cap_uvs_map_the_disk() {
        let (vertices, _) = cylinder::cylinder();
        for (first, last) in [(0, 64), (1, 65)] {
            assert_eq!(vertices[first].position(), vertices[last].position());
            assert_eq!((vertices[first].u(), vertices[last].u()), (0.0, 1.0));
        }
        for vertex in vertices.iter().filter(|vertex| vertex.ny().abs() == 1.0) {
            assert!((vertex.u() - (vertex.x() + 1.0) / 2.0).abs() < 1e-6);
            assert!((vertex.v() - (1.0 + vertex.z() * vertex.ny()) / 2.0).abs() < 1e-6);
        }
    }

    #[test]
    fn sphere_longitudes_match_positions_away_from_seam_and_poles() {
        let (vertices, indices) = sphere::sphere();
        for index in indices.into_iter().flatten() {
            let vertex = vertices[index as usize];
            if vertex.x().abs() + vertex.z().abs() > 1e-6
                && !(vertex.x() < 0.0 && vertex.z().abs() < 1e-6)
            {
                let expected = 0.5 + vertex.z().atan2(vertex.x()) / std::f32::consts::TAU;
                assert!((vertex.u() - expected).abs() < 1e-5);
            }
        }
    }
}
