// SPDX-License-Identifier: GPL-3.0-or-later

package io.github.mateusrdp.oxiguitar.spike;

import android.app.NativeActivity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.WindowInsets;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;

/**
 * The activity, with the two things native code can't do by itself: ask for a
 * document and be given it, and hear how much of the window the system's bars
 * cover. Android tells both to methods of the activity.
 */
public class MainActivity extends NativeActivity {
    private static final int OPEN = 1;

    static {
        // NativeActivity loads the library too, but native methods are only
        // looked up in libraries that Java loaded.
        System.loadLibrary("oxiguitar_spike");
    }

    /** Hands over a copy of the file that was picked, or says why there is none. */
    private static native void picked(String path, String error);

    /** How much the system's bars and the cut-outs cover, in pixels. */
    private static native void covered(int left, int top, int right, int bottom);

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            tell(insets);
            return view.onApplyWindowInsets(insets);
        });
    }

    @SuppressWarnings("deprecation") // The only ones before Android 11.
    private static void tell(WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Insets i = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            covered(i.left, i.top, i.right, i.bottom);
        } else {
            covered(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(),
                    insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom());
        }
    }

    /** Shows Android's document picker. Called from the native thread. */
    public void pick() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*");
        runOnUiThread(() -> {
            try {
                startActivityForResult(intent, OPEN);
            } catch (ActivityNotFoundException e) {
                picked(null, "This device has no document picker");
            }
        });
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == OPEN && result == RESULT_OK && data != null && data.getData() != null) {
            Uri uri = data.getData();
            new Thread(() -> copy(uri), "copy").start();
        }
    }

    /** Copies the document into the app's cache: plugins read files by their path. */
    private void copy(Uri uri) {
        File to = new File(getCacheDir(), new File(name(uri)).getName());
        try (InputStream in = getContentResolver().openInputStream(uri);
                FileOutputStream out = new FileOutputStream(to)) {
            byte[] block = new byte[1 << 16];
            for (int n = in.read(block); n >= 0; n = in.read(block)) {
                out.write(block, 0, n);
            }
        } catch (IOException | RuntimeException e) {
            picked(null, "Can't read that file: " + e.getMessage());
            return;
        }
        picked(to.getPath(), null);
    }

    private String name(Uri uri) {
        try (Cursor c = getContentResolver().query(
                uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst() && c.getString(0) != null) {
                return c.getString(0);
            }
        }
        return "document";
    }
}
