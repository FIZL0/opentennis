package io.github.fizl0.hst;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.List;

/** B874: hands one of the game's own files to another app (Settings → Save Bug Report's share sheet), read-only, by a
 *  `content://` address: Android lets no app read another's folder by path. Not exported: an app reads only the address
 *  `HstActivity.share` granted it for that share (`grantUriPermissions`). The address is the file's path inside the app's
 *  external files folder, which holds the game's data (`android.rs`). */
public class Files extends ContentProvider {
    /** The provider's name in `tools/apk.sh`'s manifest. */
    static final String AUTHORITY = "io.github.fizl0.hst.files";

    /** The `content://` address of `file`, or null when it isn't in the game's folder. */
    static Uri address(android.content.Context c, File file) throws IOException {
        File root = c.getExternalFilesDir(null);
        if (root == null) return null;
        String r = root.getCanonicalPath(), f = file.getCanonicalPath();
        if (!f.startsWith(r + File.separator)) return null;
        Uri.Builder b = new Uri.Builder().scheme("content").authority(AUTHORITY);
        for (String part : f.substring(r.length() + 1).split(File.separator)) b.appendPath(part);
        return b.build();
    }

    /** The file an address names, only inside the game's folder. */
    private File file(Uri uri) throws FileNotFoundException {
        try {
            File root = getContext().getExternalFilesDir(null);
            if (root == null) throw new FileNotFoundException("no files folder");
            File f = root;
            List<String> parts = uri.getPathSegments();
            for (String part : parts) f = new File(f, part);
            String r = root.getCanonicalPath(), p = f.getCanonicalPath();
            if (parts.isEmpty() || !p.startsWith(r + File.separator) || !f.isFile()) throw new FileNotFoundException(uri.toString());
            return f;
        } catch (IOException e) {
            throw new FileNotFoundException(e.getMessage());
        }
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (!"r".equals(mode)) throw new SecurityException("read-only");
        return ParcelFileDescriptor.open(file(uri), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    /** The name and size the receiving app shows (mail attachments, messenger uploads). */
    @Override
    public Cursor query(Uri uri, String[] columns, String selection, String[] args, String order) {
        File f;
        try {
            f = file(uri);
        } catch (FileNotFoundException e) {
            return null;
        }
        if (columns == null) columns = new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor c = new MatrixCursor(columns, 1);
        Object[] row = new Object[columns.length];
        for (int i = 0; i < columns.length; i++) {
            if (OpenableColumns.DISPLAY_NAME.equals(columns[i])) row[i] = f.getName();
            else if (OpenableColumns.SIZE.equals(columns[i])) row[i] = f.length();
        }
        c.addRow(row);
        return c;
    }

    @Override
    public String getType(Uri uri) {
        String n = uri.getLastPathSegment();
        if (n != null && n.endsWith(".zip")) return "application/zip";
        if (n != null && n.endsWith(".txt")) return "text/plain";
        return "application/octet-stream";
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        throw new UnsupportedOperationException("read-only");
    }

    @Override
    public int delete(Uri uri, String selection, String[] args) {
        throw new UnsupportedOperationException("read-only");
    }

    @Override
    public int update(Uri uri, ContentValues values, String selection, String[] args) {
        throw new UnsupportedOperationException("read-only");
    }
}
