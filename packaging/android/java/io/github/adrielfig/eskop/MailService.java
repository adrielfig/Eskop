package io.github.adrielfig.eskop;

import android.app.job.JobParameters;
import android.app.job.JobService;
import android.os.Handler;
import android.os.Looper;

/** Wakes Eskop from time to time, because Android stops the apps that are not on the screen. */
public final class MailService extends JobService {
    private static final int TIME_TO_LOOK = 40_000;

    private final Handler main = new Handler(Looper.getMainLooper());

    @Override
    public boolean onStartJob(JobParameters job) {
        Eskop.stayConnected();
        Eskop.refresh();
        main.postDelayed(() -> jobFinished(job, false), TIME_TO_LOOK);
        return true;
    }

    @Override
    public void onNetworkChanged(JobParameters job) {} // Rust connects again by itself

    @Override
    public boolean onStopJob(JobParameters job) {
        main.removeCallbacksAndMessages(null);
        return false;
    }
}
