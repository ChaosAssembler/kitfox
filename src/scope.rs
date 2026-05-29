#[macro_export]
macro_rules! scope {
    (
        $( $(#[$($s:meta)*])* ($e:expr) as $t:ty ),* $(,)?
    ) => {
        {
            #[derive(GetService)]
            #[expect(non_camel_case_types, reason="Error message readability")]
            struct scope(
                $(
                    $(#[$($s)*])* $t
                ),*
            );
            scope($($e),*)
        }
    };
}
