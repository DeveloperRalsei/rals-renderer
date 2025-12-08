use std::{cell::RefCell, rc::Rc};

use crate::{DrawNode, Node, Shader};

#[derive(Default)]
pub struct Scene {
    actors: Vec<Rc<RefCell<dyn Node>>>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_actor<N: Node + 'static>(&mut self, actor: Rc<RefCell<N>>) {
        self.actors.push(actor)
    }
}

impl DrawNode for Scene {
    fn draw(&self, shader: Shader) {
        for actor in &self.actors {
            let actor = actor.borrow();
            let model = actor.model_matrix();
            shader.set_uniform(c"model", model);
            actor.draw(shader)
        }
    }
}
