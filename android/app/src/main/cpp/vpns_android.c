#include <jni.h>

static int g_tun_fd = -1;

JNIEXPORT void JNICALL
Java_com_vpns_real_VpnsVpnService_00024VpnsNative_startTun(
        JNIEnv *env,
        jclass clazz,
        jint fd)
{
    (void)env;
    (void)clazz;

    if (fd >= 0) {
        g_tun_fd = fd;
    }
}

JNIEXPORT void JNICALL
Java_com_vpns_real_VpnsVpnService_00024VpnsNative_stopTun(
        JNIEnv *env,
        jclass clazz)
{
    (void)env;
    (void)clazz;

    /*
     * Le ParcelFileDescriptor appartient à Android.
     * Le JNI ne ferme donc PAS ce FD.
     */
    g_tun_fd = -1;
}
