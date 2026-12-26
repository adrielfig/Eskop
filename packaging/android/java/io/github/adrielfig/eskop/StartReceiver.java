package io.github.adrielfig.eskop;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

/** When the phone was turned on or Eskop was updated, Android lets the service start. */
public final class StartReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        Eskop.stayConnected();
    }
}
