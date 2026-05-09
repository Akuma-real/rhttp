pub mod api;
mod frb_generated;
mod utils;

#[cfg(target_os = "android")]
mod android_platform_verifier {
    use jni::objects::{JClass, JObject};
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_akuma_fluxseek_FluxseekApplication_initRhttpPlatformVerifier(
        mut env: JNIEnv,
        _class: JClass,
        context: JObject,
    ) {
        if let Err(error) = rustls_platform_verifier::android::init_with_env(&mut env, context) {
            let _ = env.throw_new(
                "java/lang/IllegalStateException",
                format!("Failed to initialize rhttp platform verifier: {error}"),
            );
        }
    }
}
