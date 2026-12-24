use std::path::PathBuf;

/// Validation trait for validating typed configuration values.
pub trait ConfigValidator<T> {
    fn validate(&self, value: &T) -> bool;
    fn correct(&self, value: T) -> T;
}

pub struct BoolValidator;
impl ConfigValidator<bool> for BoolValidator {
    fn validate(&self, _value: &bool) -> bool {
        true
    }
    fn correct(&self, value: bool) -> bool {
        value
    }
}

pub struct RangeValidator {
    pub min: f64,
    pub max: f64,
}
impl ConfigValidator<f64> for RangeValidator {
    fn validate(&self, value: &f64) -> bool {
        value.is_finite() && *value >= self.min && *value <= self.max
    }
    fn correct(&self, value: f64) -> f64 {
        if !value.is_finite() {
            self.min
        } else {
            value.clamp(self.min, self.max)
        }
    }
}

pub struct OptionsValidator<T: PartialEq + Clone> {
    pub options: Vec<T>,
}
impl<T: PartialEq + Clone> ConfigValidator<T> for OptionsValidator<T> {
    fn validate(&self, value: &T) -> bool {
        self.options.contains(value)
    }
    fn correct(&self, value: T) -> T {
        if self.validate(&value) {
            value
        } else {
            self.options.first().cloned().unwrap_or(value)
        }
    }
}

pub struct FolderValidator;
impl ConfigValidator<PathBuf> for FolderValidator {
    fn validate(&self, value: &PathBuf) -> bool {
        value.is_dir()
    }
    fn correct(&self, value: PathBuf) -> PathBuf {
        value
    }
}

pub struct FolderListValidator;
impl ConfigValidator<Vec<PathBuf>> for FolderListValidator {
    fn validate(&self, value: &Vec<PathBuf>) -> bool {
        value.iter().all(|p| p.is_dir())
    }
    fn correct(&self, value: Vec<PathBuf>) -> Vec<PathBuf> {
        value.into_iter().filter(|p| p.is_dir()).collect()
    }
}

pub struct ColorValidator;
impl ConfigValidator<String> for ColorValidator {
    fn validate(&self, value: &String) -> bool {
        let s = value.trim().trim_start_matches('#');
        matches!(s.len(), 6 | 8) && s.chars().all(|c| c.is_ascii_hexdigit())
    }
    fn correct(&self, value: String) -> String {
        if self.validate(&value) {
            value
        } else {
            "#0078D4".into()
        }
    }
}

/// Typed configuration entry pairing a key, default, value, and validator (`ConfigItem`).
pub struct ConfigItem<T, V: ConfigValidator<T>> {
    pub group: String,
    pub name: String,
    pub default: T,
    value: T,
    validator: V,
    pub restart: bool,
}

impl<T: Clone, V: ConfigValidator<T>> ConfigItem<T, V> {
    pub fn new(
        group: impl Into<String>,
        name: impl Into<String>,
        default: T,
        validator: V,
    ) -> Self {
        let corrected = validator.correct(default.clone());
        Self {
            group: group.into(),
            name: name.into(),
            default: corrected.clone(),
            value: corrected,
            validator,
            restart: false,
        }
    }

    pub fn restart(mut self, restart: bool) -> Self {
        self.restart = restart;
        self
    }

    pub fn get(&self) -> &T {
        &self.value
    }

    pub fn set(&mut self, value: T) {
        self.value = self.validator.correct(value);
    }

    pub fn reset(&mut self) {
        self.value = self.default.clone();
    }
}
