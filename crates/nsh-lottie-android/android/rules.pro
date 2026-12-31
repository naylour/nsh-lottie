-keep class com.naylour.nsh.lottie.LottiePlayer {
    public <init>(android.content.Context);
    public void setEventSink(java.util.function.BiConsumer);
    public void play(java.lang.String, float, boolean, boolean, java.util.function.Consumer);
    public void loadSource(java.lang.String, java.lang.String, java.lang.String, int);
    public void configurePlayback(float, int, java.lang.String, boolean, boolean, float, boolean, java.lang.String);
    public void configureRender(java.lang.String, java.lang.String, java.lang.String, java.lang.String, float, boolean, boolean, boolean, boolean, boolean, boolean, java.lang.String, boolean, java.lang.String, java.lang.String);
    public void play();
    public void pause();
    public void resume();
    public void stop();
    public void restart();
    public void cancel();
    public void seekProgress(float);
    public void seekFrame(int);
    public void seekToMarker(java.lang.String);
    public void setSpeed(float);
    public void reverseSpeed();
    public void setRepeatCount(int);
    public void setRepeatMode(java.lang.String);
    public void setSegmentFrames(int, int);
    public void setSegmentProgress(float, float);
    public void setSegmentMarker(java.lang.String);
    public void setSegmentMarkers(java.lang.String, java.lang.String, boolean);
    public void clearSegment();
    public void setRenderMode(java.lang.String);
    public void setColorOverride(java.lang.String[], int);
    public void setStrokeColorOverride(java.lang.String[], int);
    public void setOpacityOverride(java.lang.String[], int);
    public void setStrokeWidthOverride(java.lang.String[], float);
    public void clearOverrides();
    public void seek(float);
    public void release();
}
-repackageclasses 'com.naylour.nsh.lottie.internal'

# Okio references this compile-only nullability annotation.
-dontwarn javax.annotation.Nullable
