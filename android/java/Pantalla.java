package com.rsebgarcia.ferraria.tele;

import android.app.NativeActivity;
import android.content.Intent;

/** La pantalla es toda de Rust. Esto sólo distingue el botón de inicio de volver de otra app. */
public class Pantalla extends NativeActivity {
    private volatile boolean casa;

    @Override
    protected void onNewIntent(Intent i) {
        super.onNewIntent(i);
        casa = i.hasCategory(Intent.CATEGORY_HOME);
    }

    /** ¿Se llegó con el botón de inicio? Lo dice una sola vez. */
    public boolean aCasa() {
        boolean si = casa;
        casa = false;
        return si;
    }
}
