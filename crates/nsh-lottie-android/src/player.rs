use std::rc::Rc;

use nsh::{
    ComponentContext, Components, NativeComponent,
    jni::{
        JNIEnv,
        errors::Result,
        objects::{GlobalRef, JMethodID, JObject, JObjectArray, JString, JValue},
        signature::{Primitive, ReturnType},
        sys::jvalue,
    },
    proxy,
};
use nsh_core::JsonValue;

use crate::bridge::{SeekFilter, normalize_speed, parse_intrinsic_size_dp};

/// Call from the app's Android native-components hook.
pub fn register(components: &Components) {
    components.register(
        super::COMPONENT,
        Rc::new(|context| Box::new(Player::new(context))),
    );
}

struct MethodCache {
    seek_progress: JMethodID,
    play: JMethodID,
    pause: JMethodID,
    resume: JMethodID,
    stop: JMethodID,
    restart: JMethodID,
    cancel: JMethodID,
    seek_frame: JMethodID,
    set_speed: JMethodID,
    release: JMethodID,
}

impl MethodCache {
    fn resolve(env: &mut JNIEnv<'_>, view: &JObject<'_>) -> Result<Self> {
        let class = env.get_object_class(view)?;
        Ok(Self {
            seek_progress: env.get_method_id(&class, "seekProgress", "(F)V")?,
            play: env.get_method_id(&class, "play", "()V")?,
            pause: env.get_method_id(&class, "pause", "()V")?,
            resume: env.get_method_id(&class, "resume", "()V")?,
            stop: env.get_method_id(&class, "stop", "()V")?,
            restart: env.get_method_id(&class, "restart", "()V")?,
            cancel: env.get_method_id(&class, "cancel", "()V")?,
            seek_frame: env.get_method_id(&class, "seekFrame", "(I)V")?,
            set_speed: env.get_method_id(&class, "setSpeed", "(F)V")?,
            release: env.get_method_id(&class, "release", "()V")?,
        })
    }
}

struct Player {
    view: GlobalRef,
    context: ComponentContext,
    // Keep the reusable Java BiConsumer alive until the host removes the player.
    listener: Option<proxy::Proxy>,
    methods: Option<MethodCache>,
    seek_filter: SeekFilter,
}

impl Player {
    fn new(context: ComponentContext) -> Self {
        let create = |class: &str| {
            context.with_env(|env| {
                let view = env.new_object(
                    class,
                    "(Landroid/content/Context;)V",
                    &[JValue::Object(context.android_context().as_obj())],
                )?;
                env.new_global_ref(view)
            })
        };

        let result = create("com/naylour/nsh/lottie/LottiePlayer").and_then(|view| {
            let events = context.clone();
            let (listener, methods) = context.with_env(|env| {
                let methods = MethodCache::resolve(env, view.as_obj())?;
                let listener = proxy::implement(
                    env,
                    &["java.util.function.BiConsumer"],
                    move |env, method, args| {
                        if method == "accept" {
                            let name_obj = env.get_object_array_element(args, 0)?;
                            let payload_obj = env.get_object_array_element(args, 1)?;
                            if !name_obj.is_null() {
                                let name: String = env.get_string(&JString::from(name_obj))?.into();
                                let payload = if payload_obj.is_null() {
                                    String::new()
                                } else {
                                    env.get_string(&JString::from(payload_obj))?.into()
                                };
                                dispatch_native_event(&events, &name, &payload);
                            }
                        }
                        Ok(None)
                    },
                )?;
                env.call_method(
                    view.as_obj(),
                    "setEventSink",
                    "(Ljava/util/function/BiConsumer;)V",
                    &[JValue::Object(listener.as_obj())],
                )?;
                Ok((listener, methods))
            })?;
            Ok((view, Some(listener), Some(methods)))
        });

        let (view, listener, methods) = result.unwrap_or_else(|_| {
            // A host without the packaged DEX must still supply a valid View.
            (
                create("android/widget/ImageView").expect("Android ImageView"),
                None,
                None,
            )
        });

        Self {
            view,
            context,
            listener,
            methods,
            seek_filter: SeekFilter::default(),
        }
    }

    fn emit_unavailable(&self) {
        self.context.emit(
            "error",
            "native_bridge: Lottie Android player unavailable".into(),
        );
    }

    fn call_void(&self, env: &mut JNIEnv<'_>, method: JMethodID) -> Result<()> {
        // SAFETY: `method` was resolved from `self.view`'s exact Java class with signature `()V`.
        unsafe {
            env.call_method_unchecked(
                self.view.as_obj(),
                method,
                ReturnType::Primitive(Primitive::Void),
                &[],
            )?;
        }
        Ok(())
    }

    fn call_float(&self, env: &mut JNIEnv<'_>, method: JMethodID, value: f32) -> Result<()> {
        // SAFETY: `method` was resolved from `self.view`'s exact Java class with signature `(F)V`.
        unsafe {
            env.call_method_unchecked(
                self.view.as_obj(),
                method,
                ReturnType::Primitive(Primitive::Void),
                &[jvalue { f: value }],
            )?;
        }
        Ok(())
    }

    fn call_int(&self, env: &mut JNIEnv<'_>, method: JMethodID, value: i32) -> Result<()> {
        // SAFETY: `method` was resolved from `self.view`'s exact Java class with signature `(I)V`.
        unsafe {
            env.call_method_unchecked(
                self.view.as_obj(),
                method,
                ReturnType::Primitive(Primitive::Void),
                &[jvalue { i: value }],
            )?;
        }
        Ok(())
    }

    fn apply_source(&mut self, env: &mut JNIEnv<'_>, config: &JsonValue) -> Result<()> {
        if let Some(error) = config["error"].as_str() {
            self.context.emit("error", error.into());
            return Ok(());
        }
        self.seek_filter.reset();
        let kind = env.new_string(config["kind"].as_str().unwrap_or("json"))?;
        let data = env.new_string(config["data"].as_str().unwrap_or_default())?;
        let cache_key = env.new_string(config["cacheKey"].as_str().unwrap_or_default())?;
        let max_bytes = config["maxBytes"].as_i64().unwrap_or(8 * 1024 * 1024) as i32;
        env.call_method(
            self.view.as_obj(),
            "loadSource",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)V",
            &[
                JValue::Object(&kind),
                JValue::Object(&data),
                JValue::Object(&cache_key),
                JValue::Int(max_bytes),
            ],
        )?;
        Ok(())
    }

    fn apply_playback(&self, env: &mut JNIEnv<'_>, config: &JsonValue) -> Result<()> {
        let speed = config["speed"].as_f64().unwrap_or(1.0) as f32;
        let repeat_count = config["repeatCount"].as_i64().unwrap_or(0) as i32;
        let repeat_mode = env.new_string(config["repeatMode"].as_str().unwrap_or("restart"))?;
        let autoplay = config["autoplay"].as_bool().unwrap_or(true);
        let controlled = config["controlled"].as_bool().unwrap_or(false);
        let initial_progress = config["initialProgress"].as_f64();
        let has_initial = initial_progress.is_some();
        let initial = initial_progress.unwrap_or(0.0) as f32;
        let segment_text = if config["segment"].is_object() {
            config["segment"].to_string()
        } else {
            String::new()
        };
        let segment_json = env.new_string(&segment_text)?;
        env.call_method(
            self.view.as_obj(),
            "configurePlayback",
            "(FILjava/lang/String;ZZFZLjava/lang/String;)V",
            &[
                JValue::Float(speed),
                JValue::Int(repeat_count),
                JValue::Object(&repeat_mode),
                JValue::Bool(autoplay.into()),
                JValue::Bool(controlled.into()),
                JValue::Float(initial),
                JValue::Bool(has_initial.into()),
                JValue::Object(&segment_json),
            ],
        )?;
        Ok(())
    }

    fn apply_render(&self, env: &mut JNIEnv<'_>, config: &JsonValue) -> Result<()> {
        let scale_mode = env.new_string(config["scaleMode"].as_str().unwrap_or("contain"))?;
        let render_mode = env.new_string(config["renderMode"].as_str().unwrap_or("automatic"))?;
        let async_updates =
            env.new_string(config["asyncUpdates"].as_str().unwrap_or("automatic"))?;
        let reduced_mode = env.new_string(
            config["reducedMotion"]["mode"]
                .as_str()
                .unwrap_or("respect"),
        )?;
        let static_progress = config["reducedMotion"]["progress"].as_f64().unwrap_or(0.0) as f32;
        let clip_to_bounds = config["clipToBounds"].as_bool().unwrap_or(true);
        let use_comp_fps = config["useCompositionFrameRate"].as_bool().unwrap_or(false);
        let enable_merge = config["enableMergePaths"].as_bool().unwrap_or(false);
        let outline_masks = config["outlineMasksAndMattes"].as_bool().unwrap_or(false);
        let apply_opacity = config["applyOpacityToLayers"].as_bool().unwrap_or(false);
        let maintain_bounds = config["maintainOriginalImageBounds"]
            .as_bool()
            .unwrap_or(false);
        let assets_folder = env.new_string(config["imageAssetsFolder"].as_str().unwrap_or(""))?;
        let safe_mode = config["safeMode"].as_bool().unwrap_or(true);
        let overrides_text = if config["overrides"].is_array() {
            config["overrides"].to_string()
        } else {
            String::new()
        };
        let overrides_json = env.new_string(&overrides_text)?;
        let label = env.new_string(config["accessibilityLabel"].as_str().unwrap_or(""))?;

        env.call_method(
            self.view.as_obj(),
            "configureRender",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;FZZZZZZLjava/lang/String;ZLjava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Object(&scale_mode),
                JValue::Object(&render_mode),
                JValue::Object(&async_updates),
                JValue::Object(&reduced_mode),
                JValue::Float(static_progress),
                JValue::Bool(clip_to_bounds.into()),
                JValue::Bool(use_comp_fps.into()),
                JValue::Bool(enable_merge.into()),
                JValue::Bool(outline_masks.into()),
                JValue::Bool(apply_opacity.into()),
                JValue::Bool(maintain_bounds.into()),
                JValue::Object(&assets_folder),
                JValue::Bool(safe_mode.into()),
                JValue::Object(&overrides_json),
                JValue::Object(&label),
            ],
        )?;
        Ok(())
    }

    fn apply_legacy_animation(&mut self, env: &mut JNIEnv<'_>, config: &JsonValue) -> Result<()> {
        let speed = config["speed"].as_f64().unwrap_or(1.0) as f32;
        let repeat_count = if config["loop"].as_bool().unwrap_or(false) {
            -1
        } else {
            0
        };
        let controlled = config["controlled"].as_bool().unwrap_or(false);
        let playback = serde_json::json!({
            "speed": speed,
            "repeatCount": repeat_count,
            "repeatMode": "restart",
            "autoplay": !controlled,
            "controlled": controlled,
        });
        let source = serde_json::json!({
            "kind": "json",
            "data": config["json"].as_str().unwrap_or_default(),
            "maxBytes": 8 * 1024 * 1024,
        });
        self.apply_playback(env, &playback)?;
        self.apply_source(env, &source)
    }

    fn dispatch_command(
        &mut self,
        env: &mut JNIEnv<'_>,
        name: &str,
        args: &JsonValue,
    ) -> Result<()> {
        let Some(methods) = self.methods.as_ref() else {
            return Ok(());
        };
        match name {
            "play" => self.call_void(env, methods.play)?,
            "pause" => self.call_void(env, methods.pause)?,
            "resume" => self.call_void(env, methods.resume)?,
            "stop" => {
                self.seek_filter.reset();
                self.call_void(env, methods.stop)?;
            }
            "restart" => {
                self.seek_filter.reset();
                self.call_void(env, methods.restart)?;
            }
            "cancel" => self.call_void(env, methods.cancel)?,
            "seekProgress" => {
                if let Some(raw) = args["progress"].as_f64()
                    && let Some(clamped) = self.seek_filter.accept(raw)
                {
                    self.call_float(env, methods.seek_progress, clamped)?;
                }
            }
            "seekFrame" => {
                if let Some(frame) = args["frame"].as_i64() {
                    self.seek_filter.reset();
                    self.call_int(env, methods.seek_frame, frame as i32)?;
                }
            }
            "seekToMarker" => {
                if let Some(marker) = args["marker"].as_str() {
                    self.seek_filter.reset();
                    let jmarker = env.new_string(marker)?;
                    env.call_method(
                        self.view.as_obj(),
                        "seekToMarker",
                        "(Ljava/lang/String;)V",
                        &[JValue::Object(&jmarker)],
                    )?;
                }
            }
            "setSpeed" => {
                if let Some(raw) = args["speed"].as_f64()
                    && let Some(speed) = normalize_speed(raw)
                {
                    self.call_float(env, methods.set_speed, speed)?;
                }
            }
            "reverseSpeed" => {
                env.call_method(self.view.as_obj(), "reverseSpeed", "()V", &[])?;
            }
            "setRepeatCount" => {
                if let Some(count) = args["count"].as_i64() {
                    env.call_method(
                        self.view.as_obj(),
                        "setRepeatCount",
                        "(I)V",
                        &[JValue::Int(count as i32)],
                    )?;
                }
            }
            "setRepeatMode" => {
                if let Some(mode) = args["mode"].as_str() {
                    let jmode = env.new_string(mode)?;
                    env.call_method(
                        self.view.as_obj(),
                        "setRepeatMode",
                        "(Ljava/lang/String;)V",
                        &[JValue::Object(&jmode)],
                    )?;
                }
            }
            "setSegment" => self.apply_segment_command(env, args)?,
            "clearSegment" => {
                env.call_method(self.view.as_obj(), "clearSegment", "()V", &[])?;
            }
            "setRenderMode" => {
                if let Some(mode) = args["mode"].as_str() {
                    let jmode = env.new_string(mode)?;
                    env.call_method(
                        self.view.as_obj(),
                        "setRenderMode",
                        "(Ljava/lang/String;)V",
                        &[JValue::Object(&jmode)],
                    )?;
                }
            }
            "setColorOverride" => {
                if let Some(segments) = args["keypath"].as_array() {
                    let jarray = to_java_string_array(env, segments)?;
                    let argb = args["argb"].as_i64().unwrap_or(0) as i32;
                    env.call_method(
                        self.view.as_obj(),
                        "setColorOverride",
                        "([Ljava/lang/String;I)V",
                        &[JValue::Object(&jarray), JValue::Int(argb)],
                    )?;
                }
            }
            "clearOverrides" => {
                env.call_method(self.view.as_obj(), "clearOverrides", "()V", &[])?;
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_segment_command(&self, env: &mut JNIEnv<'_>, args: &JsonValue) -> Result<()> {
        match args["kind"].as_str() {
            Some("frames") => {
                let min = args["min"].as_i64().unwrap_or(0) as i32;
                let max = args["max"].as_i64().unwrap_or(0) as i32;
                env.call_method(
                    self.view.as_obj(),
                    "setSegmentFrames",
                    "(II)V",
                    &[JValue::Int(min), JValue::Int(max)],
                )?;
            }
            Some("progress") => {
                let min = args["min"].as_f64().unwrap_or(0.0) as f32;
                let max = args["max"].as_f64().unwrap_or(1.0) as f32;
                env.call_method(
                    self.view.as_obj(),
                    "setSegmentProgress",
                    "(FF)V",
                    &[JValue::Float(min), JValue::Float(max)],
                )?;
            }
            Some("marker") => {
                if let Some(name) = args["name"].as_str() {
                    let jname = env.new_string(name)?;
                    env.call_method(
                        self.view.as_obj(),
                        "setSegmentMarker",
                        "(Ljava/lang/String;)V",
                        &[JValue::Object(&jname)],
                    )?;
                }
            }
            Some("markers") => {
                if let (Some(start), Some(end)) = (args["start"].as_str(), args["end"].as_str()) {
                    let jstart = env.new_string(start)?;
                    let jend = env.new_string(end)?;
                    let inclusive = args["endInclusive"].as_bool().unwrap_or(false);
                    env.call_method(
                        self.view.as_obj(),
                        "setSegmentMarkers",
                        "(Ljava/lang/String;Ljava/lang/String;Z)V",
                        &[
                            JValue::Object(&jstart),
                            JValue::Object(&jend),
                            JValue::Bool(inclusive.into()),
                        ],
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl NativeComponent for Player {
    fn view(&self) -> &GlobalRef {
        &self.view
    }

    fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
        if self.listener.is_none() {
            if matches!(name, "source" | "animation") {
                self.emit_unavailable();
            }
            return;
        }
        let result = match (name, value) {
            ("source", Some(config)) => self.apply_source(env, config),
            ("source", None) => {
                self.destroy(env);
                Ok(())
            }
            ("playback", Some(config)) => self.apply_playback(env, config),
            ("render", Some(config)) => self.apply_render(env, config),
            ("animation", Some(config)) => self.apply_legacy_animation(env, config),
            ("animation", None) => {
                self.destroy(env);
                Ok(())
            }
            _ => Ok(()),
        };
        if result.is_err() {
            self.context.emit(
                "error",
                format!("native_bridge: failed to apply prop `{name}`").into(),
            );
        }
    }

    fn command(&mut self, env: &mut JNIEnv<'_>, name: &str, args: &JsonValue) {
        if self.listener.is_none() {
            self.emit_unavailable();
            return;
        }
        if self.dispatch_command(env, name, args).is_err() {
            self.context.emit(
                "error",
                format!("native_bridge: command `{name}` failed").into(),
            );
        }
    }

    fn set_animated_number(&mut self, env: &mut JNIEnv<'_>, name: &str, value: f64) {
        if name != "progress" {
            return;
        }
        let Some(methods) = self.methods.as_ref() else {
            return;
        };
        if let Some(clamped) = self.seek_filter.accept(value) {
            let _ = self.call_float(env, methods.seek_progress, clamped);
        }
    }

    fn destroy(&mut self, env: &mut JNIEnv<'_>) {
        if let Some(methods) = self.methods.as_ref() {
            self.seek_filter.reset();
            let _ = self.call_void(env, methods.release);
        }
    }
}

fn dispatch_native_event(events: &ComponentContext, name: &str, payload: &str) {
    match name {
        "ready" => {
            if let Some((width_dp, height_dp)) = parse_intrinsic_size_dp(payload) {
                events.set_size(width_dp, height_dp);
            }
            let json = serde_json::from_str::<JsonValue>(payload).unwrap_or(JsonValue::Null);
            events.emit("ready", json);
        }
        "repeat" => {
            let count = payload.parse::<u64>().unwrap_or(1);
            events.emit("repeat", serde_json::json!({ "count": count }));
        }
        "error" => {
            events.emit("error", payload.into());
        }
        "complete" | "cancel" | "start" | "pause" | "resume" => {
            events.emit(name, JsonValue::Null);
        }
        _ => {}
    }
}

fn to_java_string_array<'a>(
    env: &mut JNIEnv<'a>,
    segments: &[JsonValue],
) -> Result<JObjectArray<'a>> {
    let string_class = env.find_class("java/lang/String")?;
    let array = env.new_object_array(segments.len() as i32, string_class, JObject::null())?;
    for (idx, item) in segments.iter().enumerate() {
        if let Some(text) = item.as_str() {
            let jstr = env.new_string(text)?;
            env.set_object_array_element(&array, idx as i32, jstr)?;
        }
    }
    Ok(array)
}
