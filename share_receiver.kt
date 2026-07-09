import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class ShareReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val token = intent.getStringExtra("auth_token")
        val action = intent.getStringExtra("action")
        SessionManager.executeAction(context, token, action)
    }
}
