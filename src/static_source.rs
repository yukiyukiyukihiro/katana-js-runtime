use crate::{JsRuntime, private_v8 as v8};

unsafe extern "C" {
    fn v8__String__NewExternalTwoByteStatic(
        isolate: *mut v8::RealIsolate,
        data: *const u16,
        length: std::ffi::c_int,
    ) -> *const v8::String;
}

fn source_length(units: usize) -> Option<std::ffi::c_int> {
    if units > v8::String::MAX_LENGTH {
        return None;
    }
    units.try_into().ok()
}

impl JsRuntime {
    /// 不変でプロセスの終了まで存在するUTF-16の同梱ソースをV8と共有する。
    pub fn static_utf16_source<'scope>(
        scope: &v8::PinScope<'scope, '_>,
        data: &'static [u16],
    ) -> Option<v8::Local<'scope, v8::String>> {
        if data.is_empty() {
            return Some(v8::String::empty(scope));
        }
        let len = source_length(data.len())?;
        /* SAFETY: 同梱のExternalStaticStringResourceはデータを破棄しない。
         * 静的な不変スライスは全isolateより長生きし、返却ハンドルは現在のscopeに限定する。 */
        unsafe {
            scope.cast_local(|active| {
                v8__String__NewExternalTwoByteStatic(active.get_isolate_ptr(), data.as_ptr(), len)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_lengths_supported_by_v8() {
        let limit = v8::String::MAX_LENGTH;
        assert_eq!(source_length(limit).map(|n| n as usize), Some(limit));
        assert_eq!(source_length(limit + 1), None);
    }

    #[test]
    fn shares_utf16_data_without_sharing_the_isolate() {
        const SOURCE: &[u16] = &[0x65e5, 0, 0xd83d, 0xde03];
        JsRuntime::initialize();
        for _ in 0..2 {
            JsRuntime::with_context(|scope| {
                for (source, expected) in [(SOURCE, "日\0😃"), (&[][..], "")] {
                    let actual = JsRuntime::static_utf16_source(scope, source)
                        .map(|s| s.to_rust_string_lossy(scope));
                    assert_eq!(actual.as_deref(), Some(expected));
                }
            });
        }
    }
}
