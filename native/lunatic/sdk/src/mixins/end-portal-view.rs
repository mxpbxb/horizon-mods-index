fn end_portal_view(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView,
    draw: &mut horizon_client::world_geometry::WorldGeometry,
) {
    use horizon_client::containers::BlockEntity;
    use mod_api::{WorldDepth, WorldQuad};

    let mut quads = Vec::new();
    for (&(x, y, z), entity) in &game.world.block_entities {
        if !matches!(entity, BlockEntity::EndPortal | BlockEntity::EndGateway(_)) {
            continue;
        }
        let [x, y, z] = [f64::from(x), f64::from(y), f64::from(z)];
        if [x, y, z].into_iter().zip(view.camera).any(|(a, b)| (a - b).abs() > 64.0) {
            continue;
        }
        if quads.len() >= 3500 {
            break;
        }
        if matches!(entity, BlockEntity::EndGateway(_)) {
            end_gateway_faces(&mut quads, [x, y, z], view);
            continue;
        }
        let top = y + 0.749;
        let quad = |x, y, z, size, color| WorldQuad::new(
            [[x,y,z],[x,y,z+size],[x+size,y,z+size],[x+size,y,z]],
            color, WorldDepth::Tested,
        );
        quads.push(quad(x, top, z, 1.0, 0xff060910));
        quads.push(quad(x, y + 0.376, z, 1.0, 0xff060910));
        for index in 0..5 {
            let hash = (x as i64).wrapping_mul(73856093) ^ (z as i64).wrapping_mul(19349663)
                ^ (index as i64 + 1).wrapping_mul(83492791);
            let dx = ((hash & 255) as f64 / 255.0 * 0.86) + 0.05;
            let dz = (((hash >> 12) & 255) as f64 / 255.0 * 0.86) + 0.05;
            let bright = ((view.game_time as f64 * 0.06 + index as f64).sin() * 18.0 + 74.0) as u32;
            let color = 0xff000000 | ((bright / 3) << 16) | (bright << 8) | (bright + 25);
            quads.push(quad(x+dx,top+0.0001,z+dz,0.025,color));
        }
    }
    let _ = draw.quads(&quads);

    fn end_gateway_faces(
        quads: &mut Vec<mod_api::WorldQuad>,
        origin: [f64; 3],
        view: &mod_api::WorldRenderView,
    ) {
        use mod_api::{WorldDepth, WorldQuad};

        // Gateways fill the block and can be seen from the side or below.
        for axis in 0..3 {
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            let camera = view.camera[axis] - origin[axis];
            if (0.0..=1.0).contains(&camera) {
                continue;
            }
            let positive = camera > 1.0;
            // The base planes meet exactly at the edges. Only the stars
            // sit off the surface, to avoid depth fighting.
            let face = if positive { 1.0 } else { 0.0 };
            let quad = |a, b, size, layer, color| {
                let mut corners = [(a, b), (a + size, b), (a + size, b + size), (a, b + size)]
                    .map(|(a, b)| {
                        let mut point = origin;
                        point[axis] += layer;
                        point[u] += a;
                        point[v] += b;
                        point
                    });
                if !positive {
                    corners.reverse();
                }
                WorldQuad::new(corners, color, WorldDepth::Tested)
            };
            quads.push(quad(0.0, 0.0, 1.0, face, 0xff060910));
            let stars = face + if positive { 0.0001 } else { -0.0001 };
            let seed = (origin[u] as i64).wrapping_mul(73856093)
                ^ (origin[v] as i64).wrapping_mul(19349663)
                ^ (axis as i64).wrapping_mul(83492791);
            for index in 0..5 {
                let hash = seed ^ ((index as i64 + 1) * 49979687);
                let a = 0.05 + (hash & 255) as f64 / 255.0 * 0.86;
                let b = 0.05 + ((hash >> 12) & 255) as f64 / 255.0 * 0.86;
                let bright = ((view.game_time as f64 * 0.06 + index as f64).sin() * 18.0 + 74.0) as u32;
                let color = 0xff000000 | ((bright / 3) << 16) | (bright << 8) | (bright + 25);
                quads.push(quad(a, b, 0.025, stars, color));
            }
        }
    }
}
