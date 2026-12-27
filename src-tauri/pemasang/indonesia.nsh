; Tauri belum punya terjemahan Indonesia. Teks yang tidak ada di sini tampil kosong di pemasang.
LangString addOrReinstall ${LANG_INDONESIAN} "Pasang ulang"
LangString alreadyInstalled ${LANG_INDONESIAN} "Sudah terpasang"
LangString alreadyInstalledLong ${LANG_INDONESIAN} "${PRODUCTNAME} ${VERSION} sudah terpasang. Pilih yang ingin dilakukan, lalu tekan Lanjut."
LangString appRunning ${LANG_INDONESIAN} "{{product_name}} sedang berjalan. Tutup dulu, lalu coba lagi."
LangString noPermissionToCloseApp ${LANG_INDONESIAN} "{{product_name}} tidak bisa ditutup otomatis. Tutup dulu, lalu coba lagi."
LangString appRunningOkKill ${LANG_INDONESIAN} "{{product_name}} sedang berjalan.$\nTekan OK untuk menutupnya dan melanjutkan."
LangString chooseMaintenanceOption ${LANG_INDONESIAN} "Pilih yang ingin dilakukan."
LangString chooseHowToInstall ${LANG_INDONESIAN} "Pilih cara memasang ${PRODUCTNAME}."
LangString createDesktop ${LANG_INDONESIAN} "Buat pintasan di desktop"
LangString dontUninstall ${LANG_INDONESIAN} "Langsung pasang (disarankan)"
LangString dontUninstallDowngrade ${LANG_INDONESIAN} "Langsung pasang (tidak bisa untuk versi yang lebih lama)"
LangString failedToKillApp ${LANG_INDONESIAN} "{{product_name}} gagal ditutup. Tutup dulu, lalu coba lagi."
LangString installingWebview2 ${LANG_INDONESIAN} "Memasang WebView2..."
LangString newerVersionInstalled ${LANG_INDONESIAN} "Di komputer ini sudah ada ${PRODUCTNAME} yang lebih baru. Sebaiknya tidak memasang versi lama. Kalau tetap mau, pilih caranya, lalu tekan Lanjut."
LangString older ${LANG_INDONESIAN} "lama"
LangString olderOrUnknownVersionInstalled ${LANG_INDONESIAN} "${PRODUCTNAME} versi $ExistingVersionKind sudah ada di komputer ini. Pilih cara memasang versi baru, lalu tekan Lanjut."
LangString silentDowngrades ${LANG_INDONESIAN} "Versi yang lebih lama tidak bisa dipasang tanpa jendela pemasang.$\n"
LangString unableToUninstall ${LANG_INDONESIAN} "Versi lama gagal dihapus."
LangString uninstallApp ${LANG_INDONESIAN} "Hapus ${PRODUCTNAME} dari komputer ini"
LangString uninstallBeforeInstalling ${LANG_INDONESIAN} "Hapus versi lama dulu, baru pasang"
LangString unknown ${LANG_INDONESIAN} "lain"
LangString webview2AbortError ${LANG_INDONESIAN} "WebView2 gagal dipasang, padahal aplikasi ini membutuhkannya. Coba jalankan pemasangnya lagi."
LangString webview2DownloadError ${LANG_INDONESIAN} "WebView2 gagal diunduh: $Webview2DownloadResult"
LangString webview2DownloadSuccess ${LANG_INDONESIAN} "WebView2 selesai diunduh"
LangString webview2Downloading ${LANG_INDONESIAN} "Mengunduh WebView2..."
LangString webview2InstallError ${LANG_INDONESIAN} "WebView2 gagal dipasang, kode $Webview2InstallExitCode"
LangString webview2InstallSuccess ${LANG_INDONESIAN} "WebView2 selesai dipasang"
LangString deleteAppData ${LANG_INDONESIAN} "Hapus juga setelan dan topi"

; Orang yang memasang versi baru cukup menekan Lanjut. Kalau versinya sama, pilihan kedua berarti menghapus aplikasi,
; jadi di situ bawaannya tetap "Pasang ulang".
Function PilihLangsungPasang
  ReadRegStr $R9 SHCTX "${UNINSTKEY}" "DisplayVersion"
  ${If} $R9 != "${VERSION}"
    StrCpy $ReinstallPageCheck 2
  ${EndIf}
FunctionEnd
