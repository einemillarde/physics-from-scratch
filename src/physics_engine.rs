pub mod math;
pub mod collider;
pub mod body;

use collider::Collider;
use body::Body;

pub struct PhysicsWorld {
    pub bodies: Vec<Body>,
    pub colliders: Vec<Collider>
}
