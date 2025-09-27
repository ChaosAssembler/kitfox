macro_rules! proc_try {
    ($res_expr:expr) => {
        match ($res_expr) {
            Ok(ok) => ok,
            Err(err) => return err.to_compile_error().into(),
        }
    };
}
