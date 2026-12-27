package it.regia.regia

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.MediaStore
import androidx.core.content.FileProvider
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File
import kotlin.concurrent.thread

/**
 * Holds what arrives from outside until the capture field takes it: a text or a picture another app shares, a photo just
 * taken or chosen. It also opens the share sheet (lib/share.dart).
 */
class MainActivity : FlutterActivity() {
    private var shared: String? = null
    private var picture: Uri? = null

    /** Where the camera writes; kept across a restart, because the camera may push this app out of memory. */
    private var shot: Uri? = null
    private var channel: MethodChannel? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        // A recreated activity, or one reopened from the recent apps, still carries the intent it already handled.
        val old = savedInstanceState != null ||
            intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (!old) read(intent)
        shot = savedInstanceState?.getString(SHOT)?.let(Uri::parse)
        super.onCreate(savedInstanceState)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(SHOT, shot?.toString())
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (read(intent)) channel?.invokeMethod("arrived", null)
    }

    private fun read(intent: Intent): Boolean {
        if (intent.action != Intent.ACTION_SEND) return false
        if (intent.type?.startsWith("image/") == true) {
            @Suppress("DEPRECATION")
            picture = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)?.takeIf { it.scheme == "content" }
                ?: return false
            return true
        }
        if (intent.type?.startsWith("text/") != true) return false
        shared = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString() ?: return false
        return true
    }

    @Deprecated("The replacement needs an activity Flutter does not use here")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        val got = when (requestCode) {
            CAMERA -> shot.also { shot = null }
            CHOOSE -> data?.data
            else -> return
        }
        if (resultCode != RESULT_OK || got == null) return forget()
        picture = got
        channel?.invokeMethod("arrived", null)
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        channel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "regia/share").apply {
            setMethodCallHandler { call, result ->
                when (call.method) {
                    "take" -> take(result)
                    "send" -> {
                        val send = Intent(Intent.ACTION_SEND)
                            .setType("text/plain")
                            .putExtra(Intent.EXTRA_TEXT, call.arguments as String)
                        startActivity(Intent.createChooser(send, null))
                        result.success(null)
                    }
                    "camera" -> {
                        val file = File(photos().apply { mkdirs() }, "photo.jpg")
                        val to = FileProvider.getUriForFile(this@MainActivity, "$packageName.photos", file)
                        shot = to
                        val camera = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
                            .putExtra(MediaStore.EXTRA_OUTPUT, to)
                            .addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                        ask(camera, CAMERA, result)
                    }
                    "choose" -> {
                        val choose = Intent(Intent.ACTION_GET_CONTENT)
                            .addCategory(Intent.CATEGORY_OPENABLE)
                            .setType("image/*")
                        ask(choose, CHOOSE, result)
                    }
                    else -> result.notImplemented()
                }
            }
        }
    }

    private fun ask(intent: Intent, code: Int, result: MethodChannel.Result) {
        try {
            @Suppress("DEPRECATION")
            startActivityForResult(intent, code)
            result.success(null)
        } catch (_: ActivityNotFoundException) {
            result.error("no_app", null, null)
        }
    }

    /** A text as it is, or the lines of a picture, read here. Each is given once. */
    private fun take(result: MethodChannel.Result) {
        val image = picture ?: return result.success(shared).also { shared = null }
        picture = null
        thread(name = "photo") {
            // The message says what failed, never what was read.
            val lines = try {
                Photo.read(applicationContext, image)
            } catch (_: Exception) {
                null
            } catch (_: OutOfMemoryError) {
                null
            }
            forget()
            runOnUiThread { if (lines == null) result.error("photo", null, null) else result.success(lines) }
        }
    }

    private fun photos() = File(cacheDir, "photos")

    /** The photo taken for Regìa is not kept. One chosen or shared belongs to another app and is left alone. */
    private fun forget() {
        photos().deleteRecursively()
    }

    private companion object {
        const val SHOT = "shot"
        const val CAMERA = 1
        const val CHOOSE = 2
    }
}
