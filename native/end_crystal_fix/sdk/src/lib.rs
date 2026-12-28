use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct CrystalFix;

#[mod_api::horizon_mod]
impl Hooks for CrystalFix {
    fn register(&self, _: &mut dyn Registrar, _: &RegistrationContext) {}
}
