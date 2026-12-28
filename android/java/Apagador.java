package com.rsebgarcia.ferraria.tele;

import android.accessibilityservice.AccessibilityService;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityEvent;
import android.widget.Toast;

/**
 * Apaga la tele, ahora o dentro de un rato. Es un servicio de accesibilidad porque Android no le deja apagar la pantalla
 * a una app común. No pide leer la pantalla ni las teclas (ver res/xml/apagador.xml).
 */
public class Apagador extends AccessibilityService {
    private static final Handler RELOJ = new Handler(Looper.getMainLooper());
    private static volatile Apagador yo;
    /** Cuándo se apaga, en el reloj de SystemClock.elapsedRealtime; 0 si no hay nada pedido */
    private static volatile long cuando;

    private static final Runnable AVISA = () -> {
        Apagador a = yo;
        if (a != null) Toast.makeText(a, "La tele se apaga en un minuto", Toast.LENGTH_LONG).show();
    };
    private static final Runnable APAGA = () -> apagar();

    private final BroadcastReceiver seApago = new BroadcastReceiver() {
        @Override
        public void onReceive(Context c, Intent i) {
            // La apagaron antes: que no se apague sola la próxima vez que la prendan
            en(0);
        }
    };

    /** ¿Está dado el permiso? */
    public static boolean listo() {
        return yo != null;
    }

    public static boolean apagar() {
        en(0);
        Apagador a = yo;
        return a != null && a.performGlobalAction(GLOBAL_ACTION_LOCK_SCREEN);
    }

    /** Hay teles sin un acceso directo a Accesibilidad: se dice cómo llegar */
    public static void pista(Context c) {
        RELOJ.post(() -> Toast.makeText(c.getApplicationContext(),
                "Preferencias del dispositivo, Accesibilidad, Ferraria", Toast.LENGTH_LONG).show());
    }

    /** Dentro de tantos minutos; 0 lo cancela */
    public static synchronized void en(int minutos) {
        RELOJ.removeCallbacks(AVISA);
        RELOJ.removeCallbacks(APAGA);
        long ms = minutos * 60_000L;
        cuando = minutos > 0 ? SystemClock.elapsedRealtime() + ms : 0;
        if (minutos > 0) {
            RELOJ.postDelayed(AVISA, ms - 60_000L);
            RELOJ.postDelayed(APAGA, ms);
        }
    }

    /** Minutos que faltan, para arriba; 0 si no hay nada pedido */
    public static int faltan() {
        long c = cuando;
        return c == 0 ? 0 : (int) Math.max(0, (c - SystemClock.elapsedRealtime() + 59_999) / 60_000);
    }

    @Override
    protected void onServiceConnected() {
        yo = this;
        registerReceiver(seApago, new IntentFilter(Intent.ACTION_SCREEN_OFF));
    }

    @Override
    public boolean onUnbind(Intent i) {
        // Le sacaron el permiso
        yo = null;
        en(0);
        try {
            unregisterReceiver(seApago);
        } catch (IllegalArgumentException nunca) {
            // No había llegado a conectarse
        }
        return false;
    }

    @Override
    public void onAccessibilityEvent(AccessibilityEvent e) {}

    @Override
    public void onInterrupt() {}
}
