package com.naylour.nsh.lottie;

import android.animation.Animator;
import android.animation.AnimatorListenerAdapter;
import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.ColorFilter;
import android.provider.Settings;
import android.util.Log;
import android.widget.ImageView;

import com.airbnb.lottie.AsyncUpdates;
import com.airbnb.lottie.LottieComposition;
import com.airbnb.lottie.LottieCompositionFactory;
import com.airbnb.lottie.LottieDrawable;
import com.airbnb.lottie.LottieListener;
import com.airbnb.lottie.LottieProperty;
import com.airbnb.lottie.LottieTask;
import com.airbnb.lottie.RenderMode;
import com.airbnb.lottie.SimpleColorFilter;
import com.airbnb.lottie.model.KeyPath;
import com.airbnb.lottie.model.Marker;
import com.airbnb.lottie.value.LottieValueCallback;

import org.json.JSONArray;
import org.json.JSONObject;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.function.BiConsumer;
import java.util.function.Consumer;

/**
 * Native Android view hosted by NSH on the UI thread, backed by Airbnb Lottie Android 6.7.1.
 *
 * <p>Sources, playback settings, and render settings are updated independently so changing
 * playback options or KeyPath overrides never re-parses the composition JSON.
 */
public final class LottiePlayer extends ImageView {
    private static final String TAG = "nsh-lottie";
    private static final float PROGRESS_EPSILON = 1e-5f;

    private final LottieDrawable drawable = new LottieDrawable();
    private final List<OverrideEntry> appliedOverrides = new ArrayList<>();

    private BiConsumer<String, String> eventSink;
    private Consumer<String> legacyCallback;
    private LottieTask<LottieComposition> pendingTask;
    private LottieListener<LottieComposition> pendingSuccess;
    private LottieListener<Throwable> pendingFailure;

    private int generation;
    private String lastSourceKind;
    private String lastSourceIdentity;
    private boolean compositionLoaded;
    private boolean runCancelled;
    private boolean pausedByUser;
    private boolean pausedByDetach;
    private int repeatCounter;

    // Pending/current playback configuration.
    private float speed = 1.0f;
    private int repeatCount = 0;
    private int repeatMode = ValueAnimator.RESTART;
    private boolean autoplay = true;
    private boolean controlled = false;
    private boolean hasInitialProgress = false;
    private float initialProgress = 0.0f;
    private boolean hasSeekProgress = false;
    private float seekProgress = 0.0f;
    private float lastAppliedProgress = Float.NaN;
    private String pendingSegmentJson;

    // Reduced-motion policy.
    private String reducedMotionMode = "respect";
    private float reducedMotionStaticProgress = 0.0f;

    private static final class OverrideEntry {
        final KeyPath keyPath;
        final Object property;

        OverrideEntry(KeyPath keyPath, Object property) {
            this.keyPath = keyPath;
            this.property = property;
        }
    }

    public LottiePlayer(Context context) {
        super(context);
        setScaleType(ScaleType.FIT_CENTER);
        drawable.setSafeMode(true);
        drawable.setClipToCompositionBounds(true);
        installAnimatorListener();
    }

    /** Registers a single reusable event sink for the lifetime of this view. */
    public void setEventSink(BiConsumer<String, String> sink) {
        this.eventSink = sink;
    }

    private void emit(String name, String payload) {
        if (eventSink != null) {
            eventSink.accept(name, payload);
        }
    }

    private void installAnimatorListener() {
        drawable.addAnimatorListener(new AnimatorListenerAdapter() {
            @Override
            public void onAnimationStart(Animator animation) {
                runCancelled = false;
                repeatCounter = 0;
                emit("start", "");
            }

            @Override
            public void onAnimationRepeat(Animator animation) {
                repeatCounter++;
                emit("repeat", String.valueOf(repeatCounter));
            }

            @Override
            public void onAnimationCancel(Animator animation) {
                runCancelled = true;
                emit("cancel", "");
            }

            @Override
            public void onAnimationEnd(Animator animation) {
                if (runCancelled) {
                    runCancelled = false;
                    return;
                }
                if (legacyCallback != null) {
                    Consumer<String> cb = legacyCallback;
                    cb.accept(null);
                }
                emit("complete", "");
            }
        });
    }

    // -- Legacy single-shot entrypoint --

    public void play(
            String json,
            float speed,
            boolean loop,
            boolean controlled,
            Consumer<String> result
    ) {
        this.legacyCallback = result;
        configurePlayback(
                speed,
                loop ? LottieDrawable.INFINITE : 0,
                "restart",
                !controlled,
                controlled,
                0.0f,
                false,
                null
        );
        loadSource("json", json, null, 8 * 1024 * 1024);
    }

    // -- Split-prop API --

    /**
     * Loads a composition asynchronously unless the same source identity is already loaded.
     *
     * @param kind     {@code "json"} or {@code "asset"}
     * @param data     inline JSON text or relative asset path
     * @param cacheKey optional deterministic cache key
     * @param maxBytes maximum allowed UTF-8 byte length for inline JSON
     */
    public void loadSource(String kind, String data, String cacheKey, int maxBytes) {
        if (kind == null || data == null || data.isEmpty()) {
            emitError("invalid_composition: empty source");
            return;
        }
        String effectiveKey = (cacheKey != null && !cacheKey.isEmpty()) ? cacheKey : null;
        String identity = effectiveKey != null ? effectiveKey : data;
        if (kind.equals(lastSourceKind) && identity.equals(lastSourceIdentity) && (compositionLoaded || pendingTask != null)) {
            return;
        }

        if ("json".equals(kind)) {
            int byteLen = data.getBytes(StandardCharsets.UTF_8).length;
            if (maxBytes > 0 && byteLen > maxBytes) {
                emitError("oversize: " + byteLen + "/" + maxBytes);
                return;
            }
        } else if ("asset".equals(kind)) {
            if (!isSafeAssetPath(data)) {
                emitError("invalid_parameter: unsafe asset path");
                return;
            }
        } else {
            emitError("unsupported_feature: source kind " + kind);
            return;
        }

        cancelPendingLoad();
        generation++;
        final int request = generation;
        lastSourceKind = kind;
        lastSourceIdentity = identity;
        compositionLoaded = false;
        pausedByUser = false;
        pausedByDetach = false;
        lastAppliedProgress = Float.NaN;

        drawable.cancelAnimation();
        setImageDrawable(null);
        drawable.clearComposition();

        LottieTask<LottieComposition> task;
        if ("json".equals(kind)) {
            task = LottieCompositionFactory.fromJsonString(data, effectiveKey);
        } else {
            task = LottieCompositionFactory.fromAsset(getContext(), data, effectiveKey);
        }

        LottieListener<LottieComposition> onSuccess = composition -> {
            if (request != generation) {
                return;
            }
            pendingTask = null;
            pendingSuccess = null;
            pendingFailure = null;
            onCompositionReady(composition);
        };
        LottieListener<Throwable> onFailure = error -> {
            if (request != generation) {
                return;
            }
            pendingTask = null;
            pendingSuccess = null;
            pendingFailure = null;
            Log.w(TAG, "Could not load animation", error);
            String category = "asset".equals(kind) ? "resource_missing:" : "invalid_composition:";
            String msg = error != null && error.getMessage() != null
                    ? error.getMessage()
                    : "failed to parse composition";
            emitError(category + " " + msg);
        };

        pendingTask = task;
        pendingSuccess = onSuccess;
        pendingFailure = onFailure;
        task.addListener(onSuccess);
        task.addFailureListener(onFailure);
    }

    private void onCompositionReady(LottieComposition composition) {
        compositionLoaded = true;
        drawable.setComposition(composition);
        applyPlaybackSettings();
        applyPendingSegment();
        setImageDrawable(drawable);

        emit("ready", buildMetadataJson(composition));

        if (controlled) {
            float target = hasSeekProgress
                    ? seekProgress
                    : (hasInitialProgress ? initialProgress : 0.0f);
            drawable.setProgress(target);
            lastAppliedProgress = target;
            return;
        }

        if (hasInitialProgress) {
            drawable.setProgress(initialProgress);
            lastAppliedProgress = initialProgress;
        }

        if (shouldHonorReducedMotion()) {
            drawable.setProgress(clampUnit(reducedMotionStaticProgress));
            lastAppliedProgress = clampUnit(reducedMotionStaticProgress);
            return;
        }

        if (autoplay && !pausedByUser) {
            drawable.playAnimation();
        }
    }

    public void configurePlayback(
            float speed,
            int repeatCount,
            String repeatMode,
            boolean autoplay,
            boolean controlled,
            float initialProgress,
            boolean hasInitialProgress,
            String segmentJson
    ) {
        this.speed = (Float.isFinite(speed) && speed != 0.0f) ? speed : 1.0f;
        this.repeatCount = repeatCount < 0 ? LottieDrawable.INFINITE : repeatCount;
        this.repeatMode = "reverse".equals(repeatMode)
                ? ValueAnimator.REVERSE
                : ValueAnimator.RESTART;
        this.autoplay = autoplay;
        this.controlled = controlled;
        this.hasInitialProgress = hasInitialProgress;
        this.initialProgress = clampUnit(initialProgress);
        this.pendingSegmentJson = (segmentJson != null && !segmentJson.isEmpty())
                ? segmentJson
                : null;

        if (!compositionLoaded) {
            return;
        }

        applyPlaybackSettings();
        if (this.pendingSegmentJson != null) {
            applyPendingSegment();
        } else {
            clearSegmentInternal();
        }

        if (controlled) {
            drawable.cancelAnimation();
            float target = hasSeekProgress ? seekProgress : this.initialProgress;
            drawable.setProgress(target);
            lastAppliedProgress = target;
        } else if (shouldHonorReducedMotion()) {
            drawable.cancelAnimation();
            float target = clampUnit(reducedMotionStaticProgress);
            drawable.setProgress(target);
            lastAppliedProgress = target;
        } else if (autoplay && !drawable.isAnimating() && !pausedByUser) {
            drawable.playAnimation();
        }
    }

    private void applyPlaybackSettings() {
        drawable.setSpeed(speed);
        drawable.setRepeatCount(repeatCount);
        drawable.setRepeatMode(repeatMode);
    }

    public void configureRender(
            String scaleMode,
            String renderMode,
            String asyncUpdates,
            String reducedMotionMode,
            float staticProgress,
            boolean clipToBounds,
            boolean useCompositionFrameRate,
            boolean enableMergePaths,
            boolean outlineMasksAndMattes,
            boolean applyOpacityToLayers,
            boolean maintainOriginalImageBounds,
            String imageAssetsFolder,
            boolean safeMode,
            String overridesJson,
            String accessibilityLabel
    ) {
        setScaleType(parseScaleType(scaleMode));
        drawable.setRenderMode(parseRenderMode(renderMode));
        drawable.setAsyncUpdates(parseAsyncUpdates(asyncUpdates));

        this.reducedMotionMode = (reducedMotionMode != null && !reducedMotionMode.isEmpty())
                ? reducedMotionMode
                : "respect";
        this.reducedMotionStaticProgress = clampUnit(staticProgress);
        drawable.setIgnoreDisabledSystemAnimations("ignore".equals(this.reducedMotionMode));

        drawable.setClipToCompositionBounds(clipToBounds);
        drawable.setUseCompositionFrameRate(useCompositionFrameRate);
        drawable.enableMergePathsForKitKatAndAbove(enableMergePaths);
        drawable.setOutlineMasksAndMattes(outlineMasksAndMattes);
        drawable.setApplyingOpacityToLayersEnabled(applyOpacityToLayers);
        drawable.setMaintainOriginalImageBounds(maintainOriginalImageBounds);
        drawable.setImagesAssetsFolder(
                (imageAssetsFolder != null && !imageAssetsFolder.isEmpty())
                        ? imageAssetsFolder
                        : null
        );
        drawable.setSafeMode(safeMode);

        if (accessibilityLabel != null && !accessibilityLabel.isEmpty()) {
            setContentDescription(accessibilityLabel);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
        } else {
            setContentDescription(null);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        clearOverrides();
        if (overridesJson != null && !overridesJson.isEmpty()) {
            applyOverridesJson(overridesJson);
        }
    }

    // -- Imperative controller commands --

    public void play() {
        pausedByUser = false;
        if (!compositionLoaded || controlled) {
            return;
        }
        if (shouldHonorReducedMotion()) {
            drawable.setProgress(clampUnit(reducedMotionStaticProgress));
            return;
        }
        drawable.playAnimation();
    }

    public void pause() {
        pausedByUser = true;
        if (drawable.isAnimating()) {
            drawable.pauseAnimation();
            emit("pause", "");
        }
    }

    public void resume() {
        pausedByUser = false;
        if (!compositionLoaded || controlled) {
            return;
        }
        if (shouldHonorReducedMotion()) {
            return;
        }
        drawable.resumeAnimation();
        emit("resume", "");
    }

    public void stop() {
        pausedByUser = true;
        if (compositionLoaded) {
            drawable.cancelAnimation();
            drawable.setProgress(0.0f);
            lastAppliedProgress = 0.0f;
        }
    }

    public void restart() {
        pausedByUser = false;
        if (!compositionLoaded || controlled) {
            return;
        }
        drawable.cancelAnimation();
        drawable.setProgress(0.0f);
        lastAppliedProgress = 0.0f;
        if (!shouldHonorReducedMotion()) {
            drawable.playAnimation();
        }
    }

    public void cancel() {
        pausedByUser = true;
        drawable.cancelAnimation();
    }

    /** Legacy alias for {@link #seekProgress(float)}. */
    public void seek(float progress) {
        seekProgress(progress);
    }

    public void seekProgress(float progress) {
        if (!Float.isFinite(progress)) {
            return;
        }
        float clamped = clampUnit(progress);
        this.hasSeekProgress = true;
        this.seekProgress = clamped;
        if (!compositionLoaded) {
            return;
        }
        if (!Float.isNaN(lastAppliedProgress)
                && Math.abs(clamped - lastAppliedProgress) < PROGRESS_EPSILON) {
            return;
        }
        lastAppliedProgress = clamped;
        drawable.setProgress(clamped);
    }

    public void seekFrame(int frame) {
        if (!compositionLoaded) {
            return;
        }
        drawable.setFrame(frame);
        lastAppliedProgress = drawable.getProgress();
    }

    public void seekToMarker(String marker) {
        if (!compositionLoaded || marker == null || marker.isEmpty()) {
            return;
        }
        LottieComposition comp = drawable.getComposition();
        if (comp == null) {
            return;
        }
        Marker found = comp.getMarker(marker);
        if (found == null) {
            emitError("invalid_parameter: unknown marker " + marker);
            return;
        }
        drawable.setFrame(Math.round(found.startFrame));
        lastAppliedProgress = drawable.getProgress();
    }

    public void setSpeed(float speed) {
        if (!Float.isFinite(speed) || speed == 0.0f) {
            return;
        }
        this.speed = speed;
        drawable.setSpeed(speed);
    }

    public void reverseSpeed() {
        this.speed = -this.speed;
        drawable.reverseAnimationSpeed();
    }

    public void setRepeatCount(int count) {
        this.repeatCount = count < 0 ? LottieDrawable.INFINITE : count;
        drawable.setRepeatCount(this.repeatCount);
    }

    public void setRepeatMode(String mode) {
        this.repeatMode = "reverse".equals(mode)
                ? ValueAnimator.REVERSE
                : ValueAnimator.RESTART;
        drawable.setRepeatMode(this.repeatMode);
    }

    public void setSegmentFrames(int minFrame, int maxFrame) {
        if (!compositionLoaded) {
            pendingSegmentJson = "{\"kind\":\"frames\",\"min\":" + minFrame + ",\"max\":" + maxFrame + "}";
            return;
        }
        drawable.setMinAndMaxFrame(minFrame, maxFrame);
    }

    public void setSegmentProgress(float minProgress, float maxProgress) {
        float min = clampUnit(minProgress);
        float max = clampUnit(maxProgress);
        if (min > max) {
            float tmp = min;
            min = max;
            max = tmp;
        }
        if (!compositionLoaded) {
            pendingSegmentJson = "{\"kind\":\"progress\",\"min\":" + min + ",\"max\":" + max + "}";
            return;
        }
        drawable.setMinAndMaxProgress(min, max);
    }

    public void setSegmentMarker(String marker) {
        if (marker == null || marker.isEmpty()) {
            return;
        }
        if (!compositionLoaded) {
            pendingSegmentJson = "{\"kind\":\"marker\",\"name\":" + JSONObject.quote(marker) + "}";
            return;
        }
        try {
            drawable.setMinAndMaxFrame(marker);
        } catch (IllegalArgumentException err) {
            emitError("invalid_parameter: unknown marker " + marker);
        }
    }

    public void setSegmentMarkers(String start, String end, boolean endInclusive) {
        if (start == null || end == null || start.isEmpty() || end.isEmpty()) {
            return;
        }
        if (!compositionLoaded) {
            pendingSegmentJson = "{\"kind\":\"markers\",\"start\":"
                    + JSONObject.quote(start)
                    + ",\"end\":"
                    + JSONObject.quote(end)
                    + ",\"endInclusive\":"
                    + endInclusive
                    + "}";
            return;
        }
        try {
            drawable.setMinAndMaxFrame(start, end, endInclusive);
        } catch (IllegalArgumentException err) {
            emitError("invalid_parameter: unknown markers " + start + ".." + end);
        }
    }

    public void clearSegment() {
        pendingSegmentJson = null;
        if (compositionLoaded) {
            clearSegmentInternal();
        }
    }

    public void setRenderMode(String mode) {
        drawable.setRenderMode(parseRenderMode(mode));
    }

    // -- KeyPath dynamic overrides --

    public void setColorOverride(String[] keyPathSegments, int argb) {
        if (keyPathSegments == null || keyPathSegments.length == 0) {
            return;
        }
        KeyPath kp = new KeyPath(keyPathSegments);
        ColorFilter filter = new SimpleColorFilter(argb);
        drawable.addValueCallback(kp, LottieProperty.COLOR_FILTER, new LottieValueCallback<>(filter));
        appliedOverrides.add(new OverrideEntry(kp, LottieProperty.COLOR_FILTER));
    }

    public void setStrokeColorOverride(String[] keyPathSegments, int argb) {
        if (keyPathSegments == null || keyPathSegments.length == 0) {
            return;
        }
        KeyPath kp = new KeyPath(keyPathSegments);
        drawable.addValueCallback(kp, LottieProperty.STROKE_COLOR, new LottieValueCallback<>(argb));
        appliedOverrides.add(new OverrideEntry(kp, LottieProperty.STROKE_COLOR));
    }

    public void setOpacityOverride(String[] keyPathSegments, int percent) {
        if (keyPathSegments == null || keyPathSegments.length == 0) {
            return;
        }
        int clamped = Math.max(0, Math.min(100, percent));
        KeyPath kp = new KeyPath(keyPathSegments);
        drawable.addValueCallback(kp, LottieProperty.OPACITY, new LottieValueCallback<>(clamped));
        appliedOverrides.add(new OverrideEntry(kp, LottieProperty.OPACITY));
    }

    public void setStrokeWidthOverride(String[] keyPathSegments, float width) {
        if (keyPathSegments == null || keyPathSegments.length == 0 || !Float.isFinite(width)) {
            return;
        }
        float clamped = Math.max(0.0f, width);
        KeyPath kp = new KeyPath(keyPathSegments);
        drawable.addValueCallback(kp, LottieProperty.STROKE_WIDTH, new LottieValueCallback<>(clamped));
        appliedOverrides.add(new OverrideEntry(kp, LottieProperty.STROKE_WIDTH));
    }

    public void clearOverrides() {
        for (OverrideEntry entry : appliedOverrides) {
            if (entry.property == LottieProperty.COLOR_FILTER) {
                drawable.addValueCallback(entry.keyPath, LottieProperty.COLOR_FILTER, (LottieValueCallback<ColorFilter>) null);
            } else if (entry.property == LottieProperty.STROKE_COLOR) {
                drawable.addValueCallback(entry.keyPath, LottieProperty.STROKE_COLOR, (LottieValueCallback<Integer>) null);
            } else if (entry.property == LottieProperty.OPACITY) {
                drawable.addValueCallback(entry.keyPath, LottieProperty.OPACITY, (LottieValueCallback<Integer>) null);
            } else if (entry.property == LottieProperty.STROKE_WIDTH) {
                drawable.addValueCallback(entry.keyPath, LottieProperty.STROKE_WIDTH, (LottieValueCallback<Float>) null);
            }
        }
        appliedOverrides.clear();
    }

    // -- Lifecycle --

    @Override
    protected void onDetachedFromWindow() {
        if (drawable.isAnimating()) {
            pausedByDetach = true;
            drawable.pauseAnimation();
        }
        super.onDetachedFromWindow();
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        if (pausedByDetach && compositionLoaded && !controlled && !pausedByUser && !shouldHonorReducedMotion()) {
            pausedByDetach = false;
            drawable.resumeAnimation();
        }
    }

    public void release() {
        generation++;
        cancelPendingLoad();
        legacyCallback = null;
        clearOverrides();
        drawable.cancelAnimation();
        setImageDrawable(null);
        drawable.clearComposition();
        compositionLoaded = false;
        lastSourceKind = null;
        lastSourceIdentity = null;
        lastAppliedProgress = Float.NaN;
    }

    // -- Internal helpers --

    private void cancelPendingLoad() {
        if (pendingTask != null) {
            if (pendingSuccess != null) {
                pendingTask.removeListener(pendingSuccess);
            }
            if (pendingFailure != null) {
                pendingTask.removeFailureListener(pendingFailure);
            }
            pendingTask = null;
            pendingSuccess = null;
            pendingFailure = null;
        }
    }

    private void clearSegmentInternal() {
        LottieComposition comp = drawable.getComposition();
        if (comp != null) {
            drawable.setMinAndMaxFrame(
                    Math.round(comp.getStartFrame()),
                    Math.round(comp.getEndFrame())
            );
        }
    }

    private void applyPendingSegment() {
        if (pendingSegmentJson == null) {
            return;
        }
        try {
            JSONObject obj = new JSONObject(pendingSegmentJson);
            String kind = obj.optString("kind", "");
            switch (kind) {
                case "frames":
                    drawable.setMinAndMaxFrame(obj.getInt("min"), obj.getInt("max"));
                    break;
                case "progress":
                    drawable.setMinAndMaxProgress(
                            (float) obj.getDouble("min"),
                            (float) obj.getDouble("max")
                    );
                    break;
                case "marker":
                    drawable.setMinAndMaxFrame(obj.getString("name"));
                    break;
                case "markers":
                    drawable.setMinAndMaxFrame(
                            obj.getString("start"),
                            obj.getString("end"),
                            obj.optBoolean("endInclusive", false)
                    );
                    break;
                default:
                    break;
            }
        } catch (Exception err) {
            emitError("invalid_parameter: segment error " + err.getMessage());
        }
    }

    private void applyOverridesJson(String overridesJson) {
        try {
            JSONArray array = new JSONArray(overridesJson);
            for (int i = 0; i < array.length(); i++) {
                JSONObject item = array.getJSONObject(i);
                JSONArray kpArray = item.optJSONArray("keypath");
                if (kpArray == null || kpArray.length() == 0) {
                    continue;
                }
                String[] segments = new String[kpArray.length()];
                for (int j = 0; j < kpArray.length(); j++) {
                    segments[j] = kpArray.getString(j);
                }
                String kind = item.optString("kind", "");
                switch (kind) {
                    case "color":
                        setColorOverride(segments, item.getInt("value"));
                        break;
                    case "strokeColor":
                        setStrokeColorOverride(segments, item.getInt("value"));
                        break;
                    case "opacity":
                        setOpacityOverride(segments, item.getInt("value"));
                        break;
                    case "strokeWidth":
                        setStrokeWidthOverride(segments, (float) item.getDouble("value"));
                        break;
                    default:
                        break;
                }
            }
        } catch (Exception err) {
            Log.w(TAG, "Failed to apply overrides", err);
        }
    }

    private boolean shouldHonorReducedMotion() {
        if ("ignore".equals(reducedMotionMode)) {
            return false;
        }
        float scale = Settings.Global.getFloat(
                getContext().getContentResolver(),
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1.0f
        );
        return scale == 0.0f;
    }

    private void emitError(String message) {
        if (legacyCallback != null) {
            legacyCallback.accept(message);
        }
        emit("error", message);
    }

    private String buildMetadataJson(LottieComposition comp) {
        try {
            float density = getResources().getDisplayMetrics().density;
            if (density <= 0.0f) {
                density = 1.0f;
            }
            JSONObject obj = new JSONObject();
            obj.put("durationMs", comp.getDuration());
            obj.put("frameRate", comp.getFrameRate());
            obj.put("startFrame", comp.getStartFrame());
            obj.put("endFrame", comp.getEndFrame());
            obj.put("widthDp", comp.getBounds().width() / density);
            obj.put("heightDp", comp.getBounds().height() / density);
            JSONArray markersJson = new JSONArray();
            for (Marker marker : comp.getMarkers()) {
                JSONObject m = new JSONObject();
                m.put("name", marker.getName());
                m.put("startFrame", marker.startFrame);
                m.put("durationFrames", marker.durationFrames);
                markersJson.put(m);
            }
            obj.put("markers", markersJson);
            return obj.toString();
        } catch (Exception err) {
            return "{}";
        }
    }

    private static ScaleType parseScaleType(String scaleMode) {
        if (scaleMode == null) {
            return ScaleType.FIT_CENTER;
        }
        switch (scaleMode) {
            case "cover":
                return ScaleType.CENTER_CROP;
            case "stretch":
                return ScaleType.FIT_XY;
            case "center":
                return ScaleType.CENTER_INSIDE;
            case "contain":
            default:
                return ScaleType.FIT_CENTER;
        }
    }

    private static RenderMode parseRenderMode(String renderMode) {
        if (renderMode == null) {
            return RenderMode.AUTOMATIC;
        }
        switch (renderMode) {
            case "hardware":
                return RenderMode.HARDWARE;
            case "software":
                return RenderMode.SOFTWARE;
            case "automatic":
            default:
                return RenderMode.AUTOMATIC;
        }
    }

    private static AsyncUpdates parseAsyncUpdates(String asyncUpdates) {
        if (asyncUpdates == null) {
            return AsyncUpdates.AUTOMATIC;
        }
        switch (asyncUpdates) {
            case "enabled":
                return AsyncUpdates.ENABLED;
            case "disabled":
                return AsyncUpdates.DISABLED;
            case "automatic":
            default:
                return AsyncUpdates.AUTOMATIC;
        }
    }

    private static boolean isSafeAssetPath(String path) {
        if (path.isEmpty() || path.startsWith("/") || path.startsWith("\\") || path.indexOf('\0') >= 0) {
            return false;
        }
        String[] parts = path.split("[/\\\\]");
        for (String part : parts) {
            if ("..".equals(part) || part.indexOf(':') >= 0) {
                return false;
            }
        }
        return true;
    }

    private static float clampUnit(float value) {
        if (!Float.isFinite(value)) {
            return 0.0f;
        }
        return Math.max(0.0f, Math.min(1.0f, value));
    }
}
