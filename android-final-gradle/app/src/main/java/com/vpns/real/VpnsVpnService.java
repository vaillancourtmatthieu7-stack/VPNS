package com.vpns.real;

import android.content.Intent;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;

public final class VpnsVpnService extends VpnService {

    private ParcelFileDescriptor tunInterface;

    static {
        try {
            System.loadLibrary("vpns_android");
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {

        if (tunInterface == null) {
            Builder builder = new Builder();

            builder.setSession("VPNS");
            builder.setMtu(1500);

            builder.addAddress("10.0.0.2", 32);
            builder.addRoute("0.0.0.0", 0);

            tunInterface = builder.establish();
        }

        if (tunInterface == null) {
            stopSelf();
            return START_NOT_STICKY;
        }

        int tunFd = tunInterface.getFd();

        VpnsNative.startTun(tunFd);

        return START_STICKY;
    }

    @Override
    public void onDestroy() {

        VpnsNative.stopTun();

        if (tunInterface != null) {
            try {
                tunInterface.close();
            } catch (Exception ignored) {
            }

            tunInterface = null;
        }

        super.onDestroy();
    }

    public static final class VpnsNative {

        private VpnsNative() {
        }

        public static native void startTun(int fd);

        public static native void stopTun();
    }
}
