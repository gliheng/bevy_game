use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use std::time::Duration;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Tillable;

#[derive(Component)]
struct Tilled;

#[derive(Component)]
struct Seed;

#[derive(Component)]
struct Crop {
    growth_stage: u32,
    growth_timer: Timer,
}

#[derive(Component)]
struct Harvestable;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TilemapPlugin)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                player_movement,
                tilling_system,
                planting_system,
                crop_growth_system,
                harvesting_system,
            ),
        )
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2dBundle::default());
    commands.spawn((
        SpriteBundle {
            texture: asset_server.load("player.png"),
            transform: Transform::from_xyz(0.0, 0.0, 1.0), // Ensure player is on top of the map
            ..default()
        },
        Player,
    ));

    let texture_handle = asset_server.load("submission_daneeklu/tilesets/tallgrass.png");

    let map_size = TilemapSize { x: 20, y: 20 };
    let mut tile_storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();

    for y in 0..map_size.y {
        for x in 0..map_size.x {
            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn((
                    TileBundle {
                        position: tile_pos,
                        tilemap_id: TilemapId(tilemap_entity),
                        ..default()
                    },
                    Tillable,
                ))
                .id();
            tile_storage.set(&tile_pos, tile_entity);
        }
    }

    let tile_size = TilemapTileSize { x: 32.0, y: 32.0 };
    let grid_size = tile_size.into();
    let map_type = TilemapType::default();

    commands.entity(tilemap_entity).insert(TilemapBundle {
        grid_size,
        map_type,
        size: map_size,
        storage: tile_storage,
        texture: TilemapTexture::Single(texture_handle),
        tile_size,
        transform: get_tilemap_center_transform(&map_size, &grid_size, &map_type, 0.0),
        ..default()
    });
}

fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    for mut transform in query.iter_mut() {
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            transform.translation.x -= 2.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            transform.translation.x += 2.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowUp) {
            transform.translation.y += 2.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) {
            transform.translation.y -= 2.0;
        }
    }
}

fn tilling_system(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
    tile_query: Query<(Entity, &TilePos), (With<Tillable>, Without<Tilled>)>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        let player_transform = player_query.single();
        let player_pos = player_transform.translation;

        for (tile_entity, tile_pos) in tile_query.iter() {
            let tile_world_pos = Vec3::new(
                tile_pos.x as f32 * 32.0 + 16.0,
                tile_pos.y as f32 * 32.0 + 16.0,
                0.0,
            );

            if Vec3::distance(player_pos, tile_world_pos) < 32.0 {
                commands.entity(tile_entity).insert(Tilled);
            }
        }
    }
}

fn planting_system(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
    mut tile_query: Query<(Entity, &TilePos), (With<Tilled>, Without<Crop>)>,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        let player_transform = player_query.single();
        let player_pos = player_transform.translation;

        for (tile_entity, tile_pos) in tile_query.iter_mut() {
            let tile_world_pos = Vec3::new(
                tile_pos.x as f32 * 32.0 + 16.0,
                tile_pos.y as f32 * 32.0 + 16.0,
                0.0,
            );

            if Vec3::distance(player_pos, tile_world_pos) < 32.0 {
                commands.entity(tile_entity).insert(Crop {
                    growth_stage: 0,
                    growth_timer: Timer::new(Duration::from_secs(5), TimerMode::Once),
                });

                let texture_handle =
                    asset_server.load("submission_daneeklu/tilesets/plants.png");
                let layout =
                    TextureAtlasLayout::from_grid(Vec2::new(32.0, 32.0), 7, 1, None, None);
                let texture_atlas_layout = texture_atlas_layouts.add(layout);

                commands.spawn((
                    SpriteSheetBundle {
                        texture: texture_handle,
                        atlas: TextureAtlas {
                            layout: texture_atlas_layout,
                            index: 0,
                        },
                        transform: Transform::from_xyz(tile_world_pos.x, tile_world_pos.y, 1.0),
                        ..default()
                    },
                    Crop {
                        growth_stage: 0,
                        growth_timer: Timer::new(Duration::from_secs(5), TimerMode::Once),
                    },
                ));
            }
        }
    }
}

fn crop_growth_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Crop, &mut TextureAtlas)>,
) {
    for (entity, mut crop, mut atlas) in query.iter_mut() {
        crop.growth_timer.tick(time.delta());
        if crop.growth_timer.finished() {
            crop.growth_stage += 1;
            if crop.growth_stage >= 6 {
                commands.entity(entity).insert(Harvestable);
            }
            atlas.index = crop.growth_stage as usize;
            crop.growth_timer.reset();
        }
    }
}

fn harvesting_system(
    mut commands: Commands,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
    crop_query: Query<(Entity, &Transform), With<Harvestable>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyH) {
        let player_transform = player_query.single();
        let player_pos = player_transform.translation;

        for (crop_entity, crop_transform) in crop_query.iter() {
            if Vec3::distance(player_pos, crop_transform.translation) < 32.0 {
                commands.entity(crop_entity).despawn();
            }
        }
    }
}
