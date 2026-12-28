/* JNI bridge: Kotlin dev.wndavenz.pawfield.Pitterpat -> pp_* engine.
   GPL-3.0-only, same as the engine it wraps. */
#include <jni.h>
#include <string.h>
#include <stdint.h>

extern int pp_init(void);
extern const unsigned char *pp_render(int idx, float scale, int fine, int mode,
    float t, float yaw, float lift, float sit, float lean,
    float head_yaw, float head_pitch, float paw_l, float paw_r,
    float eye_open, float aux, float dt);
extern int pp_width(void);
extern int pp_height(void);
extern float pp_move_seconds(int idx, int mode);
extern float pp_drift(int idx);

JNIEXPORT jint JNICALL
Java_dev_wndavenz_pawfield_Pitterpat_init(JNIEnv *env, jobject thiz) {
    (void)env; (void)thiz;
    return pp_init();
}

/* Renders one sprite, copies RGBA pixels into the direct buffer,
   returns width<<16 | height (0 on failure). */
JNIEXPORT jint JNICALL
Java_dev_wndavenz_pawfield_Pitterpat_render(JNIEnv *env, jobject thiz,
    jint idx, jfloat scale, jint fine, jint mode, jfloat t, jfloat yaw,
    jfloat sit, jfloat lean, jfloat headYaw, jfloat headPitch,
    jfloat eyeOpen, jfloat aux, jfloat dt, jobject out) {
    (void)thiz;
    const unsigned char *px = pp_render(idx, scale, fine, mode, t, yaw, 0.0f,
        sit, lean, headYaw, headPitch, 0.0f, 0.0f, eyeOpen, aux, dt);
    int w = pp_width(), h = pp_height();
    if (!px || w <= 0 || h <= 0) return 0;
    void *dst = (*env)->GetDirectBufferAddress(env, out);
    jlong cap = (*env)->GetDirectBufferCapacity(env, out);
    if (!dst || cap < (jlong)w * h * 4) return 0;
    memcpy(dst, px, (size_t)w * h * 4);
    return (w << 16) | h;
}

JNIEXPORT jfloat JNICALL
Java_dev_wndavenz_pawfield_Pitterpat_moveSeconds(JNIEnv *env, jobject thiz,
    jint idx, jint mode) {
    (void)env; (void)thiz;
    return pp_move_seconds(idx, mode);
}

JNIEXPORT jfloat JNICALL
Java_dev_wndavenz_pawfield_Pitterpat_drift(JNIEnv *env, jobject thiz, jint idx) {
    (void)env; (void)thiz;
    return pp_drift(idx);
}
