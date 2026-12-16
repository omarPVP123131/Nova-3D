//! Undo / redo command stack (roadmap M8-114) for editors and gameplay tools.

use nova3d::ecs::World;

/// A reversible operation on the world.
pub trait Command: Send {
    fn redo(&mut self, world: &mut World);
    fn undo(&mut self, world: &mut World);
    fn label(&self) -> &str {
        "command"
    }
}

/// Holds the done/undone command stacks.
#[derive(Default)]
pub struct UndoRedo {
    done: Vec<Box<dyn Command>>,
    undone: Vec<Box<dyn Command>>,
}

impl UndoRedo {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply and record a command.
    pub fn push(&mut self, mut cmd: Box<dyn Command>, world: &mut World) {
        cmd.redo(world);
        self.done.push(cmd);
        self.undone.clear();
    }

    pub fn undo(&mut self, world: &mut World) -> bool {
        match self.done.pop() {
            Some(mut cmd) => {
                cmd.undo(world);
                self.undone.push(cmd);
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self, world: &mut World) -> bool {
        match self.undone.pop() {
            Some(mut cmd) => {
                cmd.redo(world);
                self.done.push(cmd);
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }
}
