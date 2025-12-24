use std::{any::Any, marker::PhantomData};

use crate::{Actor, ActorKind, Draw, Shader};

pub struct ActorHandle<T: Actor>(usize, PhantomData<T>);

#[derive(Default)]
pub struct Scene {
    actors: Vec<Box<dyn Actor>>,
}

impl Scene {
    pub fn add_actor<A: Actor>(&mut self, actor: A) -> ActorHandle<A> {
        let handle = ActorHandle(self.actors.len(), PhantomData);
        self.actors.push(Box::new(actor));
        handle
    }

    pub fn get_actor<A: Actor>(&self, handle: &ActorHandle<A>) -> Option<&A> {
        let actor = &**self.actors.get(handle.0)?;
        <dyn Any>::downcast_ref::<A>(actor)
    }

    pub fn get_actor_mut<A: Actor>(&mut self, handle: &ActorHandle<A>) -> Option<&mut A> {
        let actor = &mut **self.actors.get_mut(handle.0)?;
        <dyn Any>::downcast_mut::<A>(actor)
    }

    pub fn remove_actor<A: Actor>(&mut self, handle: ActorHandle<A>) -> Box<dyn Actor> {
        self.actors.remove(handle.0)
    }
}

impl Draw for Scene {
    fn draw(&self, shader: &Shader) {
        let mut lights_count = 0;

        for actor in &self.actors {
            let model = actor.model_matrix();

            shader.set_uniform(c"model", model);
            if let ActorKind::Light(_) = actor.kind() {
                lights_count += 1;
            }

            actor.draw(shader);
        }

        // shader.set_uniform(c"u_nr_of_lights", lights_count);
    }
}
