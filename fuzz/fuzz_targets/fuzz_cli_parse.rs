#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let _ = kyberlib::MlKem768EncapKey::try_from_slice(data);
});
