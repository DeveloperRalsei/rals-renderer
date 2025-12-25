use std::{any::Any, marker::PhantomData};

use crate::{Actor, Draw, Light, Shader};

pub struct ActorHandle<T: Actor>(usize, PhantomData<T>);
pub struct LightHandle<T: Light>(usize, PhantomData<T>);

const MAX_LIGHT_COUNT: i32 = 16;

#[derive(Default)]
pub struct Scene {
    actors: Vec<Box<dyn Actor>>,
    lights: Vec<Box<dyn Light>>,
}

impl Scene {
    pub fn add_actor<A: Actor>(&mut self, actor: A) -> ActorHandle<A> {
        let handle = ActorHandle(self.actors.len(), PhantomData);
        self.actors.push(Box::new(actor));
        handle
    }

    pub fn add_light<L: Light>(&mut self, actor: L) -> LightHandle<L> {
        let handle = LightHandle(self.lights.len(), PhantomData);
        self.lights.push(Box::new(actor));
        handle
    }

    pub fn get_actor<A: Actor>(&self, handle: &ActorHandle<A>) -> Option<&A> {
        let actor = &**self.actors.get(handle.0)?;
        <dyn Any>::downcast_ref::<A>(actor)
    }

    pub fn get_light<L: Light>(&self, handle: &LightHandle<L>) -> Option<&L> {
        let light = &**self.lights.get(handle.0)?;
        <dyn Any>::downcast_ref(light)
    }

    pub fn get_actor_mut<A: Actor>(&mut self, handle: &ActorHandle<A>) -> Option<&mut A> {
        let actor = &mut **self.actors.get_mut(handle.0)?;
        <dyn Any>::downcast_mut::<A>(actor)
    }

    pub fn get_light_mut<L: Light>(&mut self, handle: &LightHandle<L>) -> Option<&mut L> {
        let light = &mut **self.lights.get_mut(handle.0)?;
        <dyn Any>::downcast_mut(light)
    }

    pub fn remove_actor<A: Actor>(&mut self, handle: ActorHandle<A>) -> Box<dyn Actor> {
        self.actors.remove(handle.0)
    }

    pub fn remove_light<A: Actor>(&mut self, handle: ActorHandle<A>) -> Box<dyn Light> {
        self.lights.remove(handle.0)
    }
}

impl Draw for Scene {
    fn draw(&self, shader: &Shader) {
        let light_count = (self.lights.len() as i32).min(MAX_LIGHT_COUNT);
        shader.set_uniform(c"u_lights_count", light_count);
        for (i, light) in self.lights.iter().enumerate() {
            let model = light.model_matrix();
            shader.set_uniform(c"model", model);
            light.illuminate(shader, i);
        }

        for actor in &self.actors {
            let model = actor.model_matrix();
            shader.set_uniform(c"model", model);

            actor.draw(shader);
        }
    }
}
