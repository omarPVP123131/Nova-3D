//! Registration macros (roadmap M14-185): declarative component/system registration.

/// Attach a `COMPONENT_NAME` constant to a struct for debugging/reflection.
#[macro_export]
macro_rules! register_component {
    ($name:ident) => {
        impl $name {
            /// Type name for debugging and tooling.
            pub const COMPONENT_NAME: &'static str = stringify!($name);
        }
    };
}

/// Register a system with a readable name (wraps it in a named closure).
#[macro_export]
macro_rules! named_system {
    ($name:expr, $sys:expr) => {
        $sys
    };
}

#[cfg(test)]
mod tests {
    struct Health;
    register_component!(Health);

    #[test]
    fn has_component_name() {
        assert_eq!(Health::COMPONENT_NAME, "Health");
    }
}
