#pragma once
#include <QtCore/QBuffer>
#include <QtCore/QDateTime>
#include <QtCore/QDir>
#include <QtCore/QLocale>
#include <QtCore/QSettings>
#include <QtCore/QStandardPaths>
#include <QtCore/QStringList>
#include <QtCore/QTime>
#include <QtGui/QDesktopServices>
#include <QtGui/QIcon>
#include <QtGui/QRegion>
#include <QtNetwork/QLocalServer>
#include <QtNetwork/QLocalSocket>
#include <QtQuick/QQuickWindow>
#include <QtWidgets/QApplication>
#include <QtWidgets/QMessageBox>
#include <QtWidgets/QSystemTrayIcon>

#include <memory>

#ifdef __GLIBC__
#include <malloc.h>
#endif

#include "rust/cxx.h"

#ifdef Q_OS_WIN
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <mmsystem.h>
#pragma comment(lib, "winmm")
#endif

namespace peekoro {

// glibc keeps what was freed for later use, unless it is asked to give it back.
inline void giveMemoryBack()
{
#ifdef __GLIBC__
    malloc_trim(0);
#endif
}

// Qt's tray icon falls back to widgets where the desktop has no tray, and a widget without a
// QApplication ends the program.
inline std::unique_ptr<QApplication> newApplication(const QString &id, const QString &version)
{
    QGuiApplication::setApplicationName(QStringLiteral("Peekoro"));
    QGuiApplication::setApplicationVersion(version);
    QGuiApplication::setDesktopFileName(id);
    // The pet's window closes whenever its monitor goes away
    QGuiApplication::setQuitOnLastWindowClosed(false);
    // A few small images need no GPU: without it the pet takes about 20 MB instead of 70
    QQuickWindow::setGraphicsApi(QSGRendererInterface::Software);
    // On a scale such as 125 % Qt would draw the whole window anew whenever Peeko moves, which took
    // seven times as much of the CPU with the weather open
    if (!qEnvironmentVariableIsSet("QSG_SOFTWARE_RENDERER_FORCE_PARTIAL_UPDATES"))
        qputenv("QSG_SOFTWARE_RENDERER_FORCE_PARTIAL_UPDATES", "1");
    // No widget is drawn but the message below, so the desktop's own style would only take memory
    QApplication::setStyle(QStringLiteral("fusion"));
    static int count = 1;
    static char name[] = "peekoro";
    static char *arguments[] = {name, nullptr};
    return std::make_unique<QApplication>(count, arguments);
}

inline void run()
{
    QApplication::exec();
}

// Whether windows end up on a real screen, and not nowhere as in tests.
inline bool hasScreen()
{
    const QString platform = QGuiApplication::platformName();
    return platform != QLatin1String("offscreen") && platform != QLatin1String("minimal");
}

// Returns when the user has read it.
inline void tell(const QString &title, const QString &text, const QString &close)
{
    QMessageBox box(QMessageBox::NoIcon, title, text);
    box.addButton(close, QMessageBox::RejectRole);
    box.setIconPixmap(QGuiApplication::windowIcon().pixmap(64));
    box.setTextFormat(Qt::PlainText);
    box.exec();
}

// Whether Qt speaks Wayland. Under X11 it cannot keep a window at the edge, whatever the desktop.
inline bool isOnWayland()
{
    return QGuiApplication::platformName().startsWith(QLatin1String("wayland"));
}

inline void setIcon()
{
    QIcon icon;
    for (const int size : {16, 22, 32, 44, 48, 64, 128, 256})
        icon.addFile(QStringLiteral(":/qt/qml/dev/peekoro/app/assets/icon-%1.png").arg(size));
    QGuiApplication::setWindowIcon(icon);
}

// Shows a page in the user's browser.
inline bool visit(const QString &address)
{
    const QUrl url(address, QUrl::StrictMode);
    return url.isValid() && url.scheme() == QLatin1String("https") && QDesktopServices::openUrl(url);
}

inline QString iconOf(const QString &name, int size)
{
    QIcon icon = QDir::isAbsolutePath(name) ? QIcon(name) : QIcon::fromTheme(name);
    if (icon.isNull())
        icon = QIcon::fromTheme(QStringLiteral("application-x-executable"));
    const QPixmap picture = icon.pixmap(QSize(size, size), qApp->devicePixelRatio());
    if (picture.isNull())
        return {};
    QByteArray bytes;
    QBuffer buffer(&bytes);
    buffer.open(QIODevice::WriteOnly);
    picture.save(&buffer, "PNG");
    return QStringLiteral("data:image/png;base64,") + QString::fromLatin1(bytes.toBase64());
}

// Where the running copy listens. Only the user's own programs get there.
inline QString meetingPoint()
{
#ifdef Q_OS_LINUX
    return QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) + QStringLiteral("/peekoro");
#else
    return QStringLiteral("peekoro-") + QDir::home().dirName();
#endif
}

// Whether there is a copy already. It is asked to open its window, unless this is to stay quiet.
inline bool isRunningAlready(bool quiet)
{
    QLocalSocket socket;
    socket.connectToServer(meetingPoint());
    if (!socket.waitForConnected(1000))
        return false;
    if (!quiet) {
        // On Wayland a window only comes to the front with the token of the click that wanted it
        socket.write("open " + qgetenv("XDG_ACTIVATION_TOKEN") + '\n');
        socket.waitForBytesWritten(1000);
    }
    socket.disconnectFromServer();
    return true;
}

// Waits for other copies, for as long as the application lives.
inline void listen(rust::Fn<void()> opened)
{
    auto *server = new QLocalServer(qApp);
    server->setSocketOptions(QLocalServer::UserAccessOption);
    QObject::connect(server, &QLocalServer::newConnection, server, [server, opened] {
        while (QLocalSocket *socket = server->nextPendingConnection()) {
            socket->setReadBufferSize(4096);
            QObject::connect(socket, &QLocalSocket::disconnected, socket, &QObject::deleteLater);
            const auto read = [socket, opened] {
                if (!socket->canReadLine())
                    return;
                const QByteArray line = socket->readLine().trimmed();
                if (!line.startsWith("open"))
                    return;
                if (const QByteArray token = line.mid(5); !token.isEmpty())
                    qputenv("XDG_ACTIVATION_TOKEN", token);
                opened();
            };
            QObject::connect(socket, &QLocalSocket::readyRead, socket, read);
            read();
        }
    });
    // One that crashed leaves its file behind
    QLocalServer::removeServer(meetingPoint());
    if (!server->listen(meetingPoint()))
        qWarning("peekoro: other copies cannot find this one: %s", qPrintable(server->errorString()));
}

#ifdef Q_OS_WIN
inline QSettings startedPrograms()
{
    return QSettings(QStringLiteral("HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
                     QSettings::NativeFormat);
}
#endif

inline bool startsWithWindows()
{
#ifdef Q_OS_WIN
    return startedPrograms().contains(QStringLiteral("Peekoro"));
#else
    return false;
#endif
}

// Without a command it no longer does. Tells whether that worked.
inline bool setStartsWithWindows([[maybe_unused]] const QString &command)
{
#ifdef Q_OS_WIN
    QSettings programs = startedPrograms();
    if (command.isEmpty())
        programs.remove(QStringLiteral("Peekoro"));
    else
        programs.setValue(QStringLiteral("Peekoro"), command);
    programs.sync();
    return programs.status() == QSettings::NoError;
#else
    return false;
#endif
}

inline bool hasTray()
{
    return QSystemTrayIcon::isSystemTrayAvailable();
}

// By the user's own clock, 0 to 23.
inline std::int32_t hourNow()
{
    return QTime::currentTime().hour();
}

// How many seconds the user's clock is ahead of UTC at a moment, given in milliseconds since 1970.
inline std::int32_t clockOffset(std::int64_t moment)
{
    return QDateTime::fromMSecsSinceEpoch(moment).offsetFromUtc();
}

#ifdef Q_OS_WIN
// Returns at once, so the file has to stay where it is.
inline void playSound(rust::Slice<const std::uint8_t> file)
{
    PlaySoundW(reinterpret_cast<LPCWSTR>(file.data()), nullptr, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
}
#endif

// The languages the user prefers, the best one first.
inline QStringList systemLanguages()
{
    return QLocale::system().uiLanguages();
}

inline double devicePixelRatio(const QQuickWindow &window)
{
    return window.devicePixelRatio();
}

// Takes the pointer only inside the rectangles, the bubbles and the panel. The rectangles are given as x, y,
// width, height in sprite pixels, within the pet's stage, which begins at `top` on the right side of
// the window.
inline void setInputShape(QQuickWindow &window, rust::Slice<const std::int32_t> rects, double stageWidth,
                          double top, double pixel, rust::Slice<const QRectF> boxes)
{
    QRegion region;
    for (const QRectF &box : boxes)
        region += box.toAlignedRect();
    const double left = window.width() - stageWidth;
    for (std::size_t i = 0; i + 3 < rects.size(); i += 4) {
        const QRectF rect(left + rects[i] * pixel, top + rects[i + 1] * pixel, rects[i + 2] * pixel, rects[i + 3] * pixel);
        region += rect.toAlignedRect();
    }
    // Qt reads an empty mask as "no mask", which would take every click
    window.setMask(region.isEmpty() ? QRegion(-10, -10, 1, 1) : region);
    // The new shape reaches the compositor with the next frame, even if it looks the same
    window.update();
}

inline void requestFrame(QQuickWindow &window)
{
    window.update();
}

} // namespace peekoro
