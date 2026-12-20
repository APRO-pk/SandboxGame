//! WebAssembly plug-ins: an instrument a pack adds, run in the `wasmi`
//! interpreter. A plug-in may import nothing, so it has no way to reach a
//! file, the network or the clock; each call has a fuel budget and the
//! module a memory cap.
//!
//! A plug-in exports `read(t, altitude_m, speed_m_s, vertical_m_s,
//! mass_kg, thrust_n) -> f64`: one reading for the flight HUD.

use wasmi::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc};

/// Instructions one call may run, roughly.
pub const FUEL_PER_CALL: u64 = 1_000_000;
/// The most memory a plug-in may hold.
pub const MAX_MEMORY: usize = 1 << 20;
/// The largest plug-in file.
pub const MAX_WASM: usize = 512 * 1024;

type Read = TypedFunc<(f64, f64, f64, f64, f64, f64), f64>;

pub struct Plugin {
    store: Store<StoreLimits>,
    read: Read,
}

impl Plugin {
    /// Loads and checks a module.
    ///
    /// # Errors
    /// Too large, not valid WebAssembly, any import at all (named), too much
    /// memory, or no `read` export of the right shape.
    pub fn load(wasm: &[u8]) -> Result<Self, String> {
        if wasm.len() > MAX_WASM {
            return Err(format!("a plug-in is at most {} KB", MAX_WASM / 1024));
        }
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, wasm).map_err(|e| format!("not a valid plug-in: {e}"))?;
        if let Some(i) = module.imports().next() {
            return Err(format!(
                "plug-ins may not import anything, and this one asks for {}.{}",
                i.module(),
                i.name()
            ));
        }
        let limits = StoreLimitsBuilder::new()
            .memory_size(MAX_MEMORY)
            .memories(1)
            .tables(1)
            .instances(1)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|l| l);
        store.set_fuel(FUEL_PER_CALL).map_err(|e| e.to_string())?;
        let linker = Linker::<StoreLimits>::new(&engine);
        let instance = linker
            .instantiate_and_start(&mut store, &module)
            .map_err(|e| format!("the plug-in could not start: {e}"))?;
        let read = instance
            .get_typed_func::<(f64, f64, f64, f64, f64, f64), f64>(&store, "read")
            .map_err(|_| {
                "a plug-in must export read(t, altitude, speed, vertical, mass, thrust) -> f64"
                    .to_string()
            })?;
        Ok(Plugin { store, read })
    }

    /// One reading.
    ///
    /// # Errors
    /// The plug-in trapped or ran out of fuel.
    pub fn read(&mut self, r: &crate::lang::Readings) -> Result<f64, String> {
        self.store
            .set_fuel(FUEL_PER_CALL)
            .map_err(|e| e.to_string())?;
        let v = self
            .read
            .call(
                &mut self.store,
                (
                    r.time_s,
                    r.altitude_m,
                    r.speed_m_s,
                    r.vertical_speed_m_s,
                    r.mass_kg,
                    r.thrust_n,
                ),
            )
            .map_err(|e| format!("the plug-in stopped: {e}"))?;
        if v.is_finite() {
            Ok(v)
        } else {
            Err("the plug-in gave a value that is not a number".into())
        }
    }
}

/// The example plug-in, as WebAssembly text: kinetic energy in megajoules.
pub const EXAMPLE_WAT: &str = r#"(module
  (func (export "read") (param $t f64) (param $alt f64) (param $v f64) (param $vs f64) (param $m f64) (param $thrust f64) (result f64)
    ;; ½ m v², in MJ
    (f64.div (f64.mul (f64.mul (f64.const 0.5) (local.get $m)) (f64.mul (local.get $v) (local.get $v))) (f64.const 1000000))))"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Readings;

    fn wasm(wat: &str) -> Vec<u8> {
        wat::parse_str(wat).expect("wat")
    }

    #[test]
    fn an_instrument_reads_the_flight() {
        let mut p = Plugin::load(&wasm(EXAMPLE_WAT)).expect("load");
        let v = p
            .read(&Readings {
                speed_m_s: 1000.0,
                mass_kg: 2000.0,
                ..Readings::default()
            })
            .expect("read");
        assert!((v - 1000.0).abs() < 1e-9);
    }

    #[test]
    fn a_plugin_that_asks_for_files_or_the_network_is_refused() {
        for (m, f) in [
            ("wasi_snapshot_preview1", "fd_read"),
            ("env", "fetch"),
            ("wasi_snapshot_preview1", "sock_open"),
        ] {
            let wat = format!(
                r#"(module (import "{m}" "{f}" (func (param i32) (result i32)))
                   (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64) (f64.const 0)))"#
            );
            let e = Plugin::load(&wasm(&wat)).err().expect("refused");
            assert!(e.contains(&format!("{m}.{f}")), "{e}");
        }
    }

    #[test]
    fn an_endless_loop_runs_out_of_fuel() {
        let wat = r#"(module (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64)
            (loop $l (br $l)) (f64.const 0)))"#;
        let mut p = Plugin::load(&wasm(wat)).expect("load");
        assert!(p.read(&Readings::default()).is_err());
        // It can be called again: the fuel is topped up for each call.
        assert!(p.read(&Readings::default()).is_err());
    }

    #[test]
    fn memory_is_capped() {
        let wat = r#"(module (memory 1)
            (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64)
              (f64.convert_i32_s (memory.grow (i32.const 100)))))"#;
        let mut p = Plugin::load(&wasm(wat)).expect("load");
        // memory.grow returns -1 when refused.
        assert_eq!(p.read(&Readings::default()).expect("read"), -1.0);
        let big = r#"(module (memory 100) (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64) (f64.const 0)))"#;
        assert!(Plugin::load(&wasm(big)).is_err());
    }

    #[test]
    fn a_missing_read_export_is_named() {
        let e = Plugin::load(&wasm("(module)")).err().expect("no read");
        assert!(e.contains("read("), "{e}");
    }
}
