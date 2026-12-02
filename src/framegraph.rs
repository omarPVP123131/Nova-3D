//! Declarative frame graph (roadmap M2-33). A render frame is expressed as an
//! ordered list of named passes operating on a shared mutable context. This is
//! the scaffold onto which transient render resources, post-processing and
//! shadow passes are layered later.

/// An ordered list of named render passes over a context `C`.
pub struct FrameGraph<C> {
    passes: Vec<Pass<C>>,
    names: Vec<String>,
}

struct Pass<C> {
    run: Box<dyn FnMut(&mut C)>,
}

impl<C> Default for FrameGraph<C> {
    fn default() -> Self {
        Self {
            passes: Vec::new(),
            names: Vec::new(),
        }
    }
}

impl<C> FrameGraph<C> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a pass.
    pub fn pass<F: FnMut(&mut C) + 'static>(&mut self, name: &str, run: F) -> &mut Self {
        self.passes.push(Pass { run: Box::new(run) });
        self.names.push(name.to_string());
        self
    }

    /// Execute every pass in order over `ctx`.
    pub fn execute(&mut self, ctx: &mut C) {
        for p in self.passes.iter_mut() {
            (p.run)(ctx);
        }
    }

    pub fn pass_count(&self) -> usize {
        self.passes.len()
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_run_in_order() {
        let mut g: FrameGraph<Vec<String>> = FrameGraph::new();
        g.pass("a", |c: &mut Vec<String>| c.push("a".into()));
        g.pass("b", |c: &mut Vec<String>| c.push("b".into()));
        g.pass("c", |c: &mut Vec<String>| c.push("c".into()));

        let mut ctx = Vec::new();
        g.execute(&mut ctx);
        assert_eq!(ctx, vec!["a", "b", "c"]);
        assert_eq!(g.names(), &["a", "b", "c"]);
    }
}
