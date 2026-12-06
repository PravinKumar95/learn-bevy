use bevy::prelude::*;
use bevy::shape::{BoundingVolume, IntersectsVolume};
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (spawn_ball, spawn_paddles, spawn_camera))
        .add_systems(
            FixedUpdate,
            (
                project_position,
                move_ball.before(project_position),
                handle_collision.after(move_ball),
            ),
        )
        .run();
}

const PADDLE_SHAPE: Rectangle = Rectangle::new(20., 50.);
const PADDLE_COLOR: Color = Color::srgb(1., 1., 1.);
const BALL_SPEED: f32 = 2.0;

enum Collision {
    LEFT,
    RIGHT,
    TOP,
    BOTTOM,
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Ai;

#[derive(Component)]
#[require(Position, Velocity = Velocity(Vec2::new(BALL_SPEED, 0.)), Collider = Collider(Rectangle::new(5.,5.)))]
struct Ball;

#[derive(Component)]
#[require(Position, Velocity, Collider = Collider(PADDLE_SHAPE))]
struct Paddle;

#[derive(Component, Default)]
#[require(Transform)]
struct Position(Vec2);

#[derive(Component, Default)]
struct Velocity(Vec2);

#[derive(Component, Default)]
struct Collider(Rectangle);

impl Collider {
    pub fn half_size(&self) -> Vec2 {
        self.0.half_size
    }
}

fn spawn_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mesh = meshes.add(Circle::new(5.));
    let material = materials.add(Color::srgb(1., 0., 0.));
    commands.spawn((Ball, Mesh2d(mesh), MeshMaterial2d(material)));
}

fn spawn_paddles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let mesh = meshes.add(PADDLE_SHAPE);
    let material = materials.add(PADDLE_COLOR);
    let window_half_size = window.size() / 2.;
    let padding = 20.;
    commands.spawn((
        Player,
        Paddle,
        Mesh2d(mesh.clone()),
        MeshMaterial2d(material.clone()),
        Position(Vec2 {
            x: -window_half_size.x + padding,
            y: 0.,
        }),
    ));

    commands.spawn((
        Ai,
        Paddle,
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Position(Vec2 {
            x: window_half_size.x - padding,
            y: 0.,
        }),
    ));
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn project_position(mut query: Query<(&mut Transform, &Position)>) {
    for (mut transform, position) in &mut query {
        transform.translation = position.0.extend(0.);
    }
}

fn move_ball(query: Single<(&mut Position, &Velocity), With<Ball>>) {
    let (mut position, velocity) = query.into_inner();
    position.0 += velocity.0 * BALL_SPEED;
}

fn collide_with_side(ball: Aabb2d, wall: Aabb2d) -> Option<Collision> {
    let intersection = ball.intersects(&wall);
    if !intersection {
        return None;
    }

    let closest_point = wall.closest_point(ball.center());
    let offset = closest_point;

    let side = if offset.x.abs() > offset.y.abs() {
        if offset.x < 0. {
            Collision::LEFT
        } else {
            Collision::RIGHT
        }
    } else if offset.y > 0. {
        Collision::TOP
    } else {
        Collision::BOTTOM
    };

    Some(side)
}

fn handle_collision(
    ball: Single<(&mut Velocity, &Position, &Collider), With<Ball>>,
    other_things: Query<(&Position, &Collider), Without<Ball>>,
) {
    let (mut ball_velocity, ball_position, ball_collider) = ball.into_inner();

    for (other_position, other_collider) in &other_things {
        if let Some(collision) = collide_with_side(
            Aabb2d::new(ball_position.0, ball_collider.half_size()),
            Aabb2d::new(other_position.0, other_collider.half_size()),
        ) {
            match collision {
                Collision::LEFT => {
                    ball_velocity.0.x *= -1.;
                }
                Collision::RIGHT => {
                    ball_velocity.0.x *= -1.;
                }
                Collision::TOP => {
                    ball_velocity.0.y *= -1.;
                }
                Collision::BOTTOM => {
                    ball_velocity.0.y *= -1.;
                }
            }
        }
    }
}
