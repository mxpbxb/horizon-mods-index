fn end_gateway_player_entry(
    game: &Game<'_>,
    position: Vec3,
    height: f64,
    found: (bool, Option<[i32; 3]>),
) -> (bool, Option<[i32; 3]>) {
    let (portal, gateway) = found;
    if gateway.is_none() {
        return (portal, None);
    }
    let x = position.x.floor() as i32;
    let z = position.z.floor() as i32;
    let first_y = position.y.floor() as i32;
    let top = position.y + height;
    // A shoulder clipping the edge should not activate the gateway. The
    // centerline must cross its column and actually overlap it vertically.
    let gateway = (first_y..top.ceil() as i32)
        .map(|y| [x, y, z])
        .find(|&pos| &*game.block_name(pos) == "minecraft:end_gateway");
    (portal, gateway)
}
