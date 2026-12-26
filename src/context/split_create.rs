use super::{process_open_url, ContextGrid, ContextManager, ContextManagerConfig};
use crate::event::RioEvent;
use terminal_backend::config::Config;
use terminal_backend::event::EventListener;

fn manager_config_from(config: Config) -> ContextManagerConfig {
    let (shell, working_dir) = process_open_url(
        config.shell.to_owned(),
        config.working_dir.to_owned(),
        config.editor.to_owned(),
        None,
    );
    ContextManagerConfig {
        #[cfg(test)]
        dead_pty: false,
        cwd: config.navigation.current_working_directory,
        shell,
        working_dir,
        spawn_performer: true,
        #[cfg(not(target_os = "windows"))]
        use_fork: config.use_fork,
        shell_integration: config.shell_integration,
        is_native: config.navigation.is_native(),
        split_color: config.colors.split,
        split_active_color: config.colors.split_active,
        panel: config.panel,
        title: config.title,
        keyboard: config.keyboard,
        scrollback_history_limit: config.scrollback_history_limit,
        scrollback_compression: config.scrollback_compression,
        grapheme_clustering: config.grapheme_clustering,
        colors: terminal_backend::config::colors::term::List::from(&config.colors),
        cursor_shape: config.cursor.shape,
        cursor_blinking: config.cursor.blinking,
    }
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    fn resolve_working_dir(&self) -> Option<String> {
        if !self.config.cwd {
            return self.config.working_dir.clone();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let current = self.current();
            if let Ok(path) =
                teletypewriter::foreground_process_path(*current.main_fd, current.shell_pid)
            {
                return Some(path.to_string_lossy().to_string());
            }
            self.config.working_dir.clone()
        }
        #[cfg(target_os = "windows")]
        {
            None
        }
    }

    fn insert_split(
        &mut self,
        rich_text_id: usize,
        split_down: bool,
        config: &ContextManagerConfig,
    ) {
        match Self::create_context(
            self.event_proxy.clone(),
            self.window_id,
            rich_text_id,
            self.current().dimension,
            config,
        ) {
            Ok(new_context) => {
                if split_down {
                    self.contexts[self.current_index].split_down(new_context);
                } else {
                    self.contexts[self.current_index].split_right(new_context);
                }
                self.sync_current_route();
            }
            Err(..) => log::error!("not able to create a new context"),
        }
    }

    pub fn split(&mut self, rich_text_id: usize, split_down: bool) {
        let mut cloned_config = self.config.clone();
        if let Some(dir) = self.resolve_working_dir() {
            cloned_config.working_dir = Some(dir);
        }
        self.insert_split(rich_text_id, split_down, &cloned_config);
    }

    pub fn split_from_config(&mut self, rich_text_id: usize, split_down: bool, config: Config) {
        let manager_config = manager_config_from(config);
        self.insert_split(rich_text_id, split_down, &manager_config);
    }

    fn push_new_tab(&mut self, redirect: bool, rich_text_id: usize, working_dir: Option<String>) {
        let last_index = self.contexts.len();
        let mut cloned_config = self.config.clone();
        if working_dir.is_some() {
            cloned_config.working_dir = working_dir;
        }
        let dimension = if self.current_grid().len() > 1 {
            self.current_grid().grid_dimension()
        } else {
            self.current().dimension
        };
        let Ok(new_context) = Self::create_context(
            self.event_proxy.clone(), self.window_id, rich_text_id, dimension, &cloned_config,
        ) else {
            log::error!("not able to create a new context");
            return;
        };
        let scaled_margin = self.contexts[self.current_index].scaled_margin;
        self.contexts.push(ContextGrid::new(
            new_context, scaled_margin, self.config.split_color,
            self.config.split_active_color, self.config.panel,
        ));
        if redirect {
            self.current_index = last_index;
            self.sync_current_route();
        }
    }

    #[inline]
    pub fn add_context(&mut self, redirect: bool, rich_text_id: usize) {
        let working_dir = self.resolve_working_dir();
        if self.config.is_native {
            self.event_proxy
                .send_event(RioEvent::CreateNativeTab(working_dir), self.window_id);
            return;
        }
        if self.contexts.len() < self.capacity {
            self.push_new_tab(redirect, rich_text_id, working_dir);
        }
    }
}
