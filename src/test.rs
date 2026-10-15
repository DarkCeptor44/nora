#[macro_export]
#[doc(hidden)]
macro_rules! declare_mod {
    ($name:ident) => {
        #[cfg(not(feature = "bench"))]
        pub(crate) mod $name;
        #[cfg(feature = "bench")]
        pub mod $name;
    };
}
