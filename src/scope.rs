#[macro_export]
macro_rules! scope {
    (
        $( $(#[$($s:meta)*])* ($e:expr) as $t:ty ),* $(,)?
    ) => {
        {
            #[derive(::kitfox::GetService)]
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
