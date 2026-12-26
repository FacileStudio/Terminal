macro_rules! impl_exiting_callback {
    () => {
        fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
            self.router.routes.clear();
            self.router.clipboard = Clipboard::new_nop();
            std::process::exit(0);
        }
    };
}
