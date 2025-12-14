use std::{any::Any, marker::PhantomData};

use crate::{Draw, Node, Shader};

pub struct ActorHandle<T: Node>(pub usize, pub PhantomData<T>);

#[derive(Default)]
pub struct Scene {
    actors: Vec<Box<dyn Node>>,
}

impl Scene {
    pub fn add_actor<N: Node + 'static>(&mut self, actor: N) -> ActorHandle<N> {
        let handle = ActorHandle(self.actors.len(), PhantomData);
        self.actors.push(Box::new(actor));
        handle
    }

    pub fn get_actor<N: Node + 'static>(&self, handle: &ActorHandle<N>) -> Option<&N> {
        let actor = &**self.actors.get(handle.0)?;
        <dyn Any>::downcast_ref(actor)
    }

    pub fn get_actor_mut<N: Node + 'static>(&mut self, handle: &ActorHandle<N>) -> Option<&mut N> {
        let actor = &mut **self.actors.get_mut(handle.0)?;
        <dyn Any>::downcast_mut(actor)
    }
}

impl Draw for Scene {
    fn draw(&self, shader: &Shader) {
        for actor in &self.actors {
            let model = actor.model_matrix();

            shader.set_uniform(c"model", model);

            actor.draw(shader);
        }
    }
}
