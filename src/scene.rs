use crate::{Draw, Node, Shader};

#[derive(Clone, Copy)]
pub struct ActorHandle(usize);

#[derive(Default)]
pub struct Scene<'actors> {
    actors: Vec<&'actors mut dyn Node>,
}

impl<'actors> Scene<'actors> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_actor<N: Node + 'actors>(&mut self, actor: &'actors mut N) -> ActorHandle {
        let handle = ActorHandle(self.actors.len());
        self.actors.push(actor);
        handle
    }

    pub fn get_actor(&mut self, handle: ActorHandle) -> &mut dyn Node {
        self.actors[handle.0]
    }
}

impl Draw for Scene<'_> {
    fn draw(&self, shader: &Shader) {
        for actor in &self.actors {
            let model = actor.model_matrix();

            shader.set_uniform(c"model", model);

            actor.draw(shader);
        }
    }
}
