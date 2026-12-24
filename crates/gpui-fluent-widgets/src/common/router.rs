/// Single route history entry matching `RouteItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteItem {
    pub stack_id: String,
    pub route_key: String,
}

/// History stack tracking visited routes within a stacked view.
#[derive(Debug, Clone, Default)]
pub struct StackedHistory {
    history: Vec<String>,
    default_route: Option<String>,
}

impl StackedHistory {
    pub fn set_default(&mut self, route_key: impl Into<String>) {
        self.default_route = Some(route_key.into());
    }

    pub fn push(&mut self, route_key: impl Into<String>) {
        let key = route_key.into();
        if self.history.last() != Some(&key) {
            self.history.push(key);
        }
    }

    pub fn pop(&mut self) -> Option<String> {
        if self.history.len() > 1 {
            self.history.pop();
            self.history.last().cloned()
        } else {
            self.default_route.clone()
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.history
            .last()
            .map(String::as_str)
            .or(self.default_route.as_deref())
    }

    pub fn can_go_back(&self) -> bool {
        self.history.len() > 1
    }
}

/// Back/forward navigation router for back/forward route history.
#[derive(Debug, Clone, Default)]
pub struct Router {
    items: Vec<RouteItem>,
    cursor: Option<usize>,
}

impl Router {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_default(&mut self, stack_id: impl Into<String>, route_key: impl Into<String>) {
        let item = RouteItem {
            stack_id: stack_id.into(),
            route_key: route_key.into(),
        };
        if self.items.is_empty() {
            self.items.push(item);
            self.cursor = Some(0);
        } else {
            self.items[0] = item;
        }
    }

    pub fn push(&mut self, stack_id: impl Into<String>, route_key: impl Into<String>) {
        let item = RouteItem {
            stack_id: stack_id.into(),
            route_key: route_key.into(),
        };
        if self.current() == Some(&item) {
            return;
        }
        if let Some(c) = self.cursor {
            self.items.truncate(c + 1);
        }
        self.items.push(item);
        self.cursor = Some(self.items.len() - 1);
    }

    pub fn pop(&mut self) -> Option<&RouteItem> {
        let c = self.cursor?;
        if c == 0 {
            return self.items.first();
        }
        self.cursor = Some(c - 1);
        self.items.get(c - 1)
    }

    pub fn forward(&mut self) -> Option<&RouteItem> {
        let c = self.cursor?;
        if c + 1 >= self.items.len() {
            return self.items.get(c);
        }
        self.cursor = Some(c + 1);
        self.items.get(c + 1)
    }

    pub fn current(&self) -> Option<&RouteItem> {
        self.cursor.and_then(|i| self.items.get(i))
    }

    pub fn can_pop(&self) -> bool {
        self.cursor.is_some_and(|c| c > 0)
    }

    pub fn can_forward(&self) -> bool {
        self.cursor.is_some_and(|c| c + 1 < self.items.len())
    }
}
