package it.regia.regia

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import com.googlecode.leptonica.android.AdaptiveMap
import com.googlecode.leptonica.android.Binarize
import com.googlecode.leptonica.android.Convert
import com.googlecode.leptonica.android.Pix
import com.googlecode.leptonica.android.ReadFile
import com.googlecode.leptonica.android.Rotate
import com.googlecode.leptonica.android.Skew
import com.googlecode.tesseract.android.TessBaseAPI
import java.io.File
import java.io.IOException

/**
 * Reads the words of a picture on the phone, with Tesseract and the Italian model in the app: nothing is sent anywhere.
 * The picture is corrected first, with the steps and the defaults measured in docs/experiments/ocr-01.
 */
object Photo {
    /** Longer sides are halved: a page still has letters tall enough, and a big picture would not fit in memory. */
    private const val MAX_SIDE = 3000
    private const val MODEL = "ita.traineddata"

    /** The lines of [uri], each with its height in pixels. Slow: never on the main thread. */
    fun read(context: Context, uri: Uri): List<Map<String, Any>> {
        val even = open(context, uri).let { picture ->
            val pix = ReadFile.readBitmap(picture) ?: throw IOException("unreadable picture")
            picture.recycle()
            step(step(pix, Convert::convertTo8), AdaptiveMap::backgroundNormMorph)
        }
        val ink = Binarize.sauvolaBinarizeTiled(even) ?: throw IOException("no ink")
        val angle = Skew.findSkew(ink)
        ink.recycle()
        val page = step(step(even) { Rotate.rotate(it, angle, true, false) }, Binarize::sauvolaBinarizeTiled)
        val tess = TessBaseAPI()
        try {
            if (!tess.init(model(context).path, "ita")) throw IOException("no model")
            tess.pageSegMode = TessBaseAPI.PageSegMode.PSM_AUTO
            tess.setImage(page)
            // Recognises the page; the iterator then walks what was found.
            tess.utF8Text
            val lines = mutableListOf<Map<String, Any>>()
            val it = tess.resultIterator ?: return lines
            val level = TessBaseAPI.PageIteratorLevel.RIL_TEXTLINE
            it.begin()
            do {
                val text = it.getUTF8Text(level)?.trim().orEmpty()
                val box = it.getBoundingBox(level)
                if (text.isNotEmpty()) lines += mapOf("text" to text, "height" to box[3] - box[1])
            } while (it.next(level))
            it.delete()
            return lines
        } finally {
            tess.recycle()
            page.recycle()
        }
    }

    /** The next picture of a chain; the one before is released, whatever happens. */
    private fun step(pix: Pix, next: (Pix) -> Pix?): Pix = try {
        next(pix) ?: throw IOException("picture not corrected")
    } finally {
        pix.recycle()
    }

    private fun open(context: Context, uri: Uri): Bitmap {
        fun <T> stream(use: (java.io.InputStream) -> T): T =
            (context.contentResolver.openInputStream(uri) ?: throw IOException("no picture")).use(use)
        val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        stream { BitmapFactory.decodeStream(it, null, size) }
        val options = BitmapFactory.Options().apply {
            inSampleSize = 1
            while (maxOf(size.outWidth, size.outHeight) / inSampleSize > MAX_SIDE) inSampleSize *= 2
        }
        val picture = stream { BitmapFactory.decodeStream(it, null, options) } ?: throw IOException("not a picture")
        // The camera writes how it was held instead of turning the picture.
        val degrees = when (
            stream { ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL) }
        ) {
            ExifInterface.ORIENTATION_ROTATE_90 -> 90f
            ExifInterface.ORIENTATION_ROTATE_180 -> 180f
            ExifInterface.ORIENTATION_ROTATE_270 -> 270f
            else -> return picture
        }
        val turn = Matrix().apply { postRotate(degrees) }
        return Bitmap.createBitmap(picture, 0, 0, picture.width, picture.height, turn, true)
            .also { if (it !== picture) picture.recycle() }
    }

    /** The folder Tesseract reads its model from; copied out of the app once, whole or not at all. */
    private fun model(context: Context): File {
        val home = File(context.noBackupFilesDir, "ocr")
        val file = File(home, "tessdata/$MODEL")
        if (!file.exists()) {
            file.parentFile?.mkdirs()
            val partial = File(home, "partial")
            context.assets.open(MODEL).use { from -> partial.outputStream().use { from.copyTo(it) } }
            if (!partial.renameTo(file)) throw IOException("no room for the model")
        }
        return home
    }
}
