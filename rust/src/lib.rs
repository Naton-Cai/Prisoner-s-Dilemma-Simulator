use godot::classes::{Label, Sprite2D, Texture2D};
use godot::prelude::*;
use rand::prelude::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

//our implentation for personality types
#[derive(GodotConvert, Var, Export, Debug)]
#[godot(via = GString)]
pub enum Personality {
    Greedy,
    Cooperative,
}

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct Bugster {
    health_points: i32,
    personality: Personality,
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Bugster {
    fn init(base: Base<Node2D>) -> Self {
        let mut instance = Self {
            health_points: 0,
            personality: Personality::Cooperative,
            base,
        };
        instance.create_children();
        instance
    }

    fn physics_process(&mut self, delta: f64) {
        let velocity = Vector2::new(
            rand::random_range(-1.0..=1.0),
            rand::random_range(-1.0..=1.0),
        ) * 400.0;
        self.base_mut().translate(velocity * delta as f32);
    }
}

#[godot_api]
impl Bugster {
    #[func]
    fn create_bugster(personality_type: Personality, hitpoints: i32) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            health_points: hitpoints,
            personality: personality_type,
            base,
        })
    }

    //initalize the children of the bugster
    pub fn create_children(&mut self) {
        //set sprite
        let mut sprite = Sprite2D::new_alloc();
        let texture: Gd<Texture2D> = load("res://icon.svg");
        sprite.set_texture(&texture);
        self.base.to_gd().add_child(&sprite);
    }
}
