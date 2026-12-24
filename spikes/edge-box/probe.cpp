// Plays the user and the window underneath: moves a fake pointer, reports what reaches it.
#include "log.h"
#include <functional>
#include "qwayland-fake-input.h"
#include <QDBusInterface>
#include <QDBusReply>
#include <QDBusUnixFileDescriptor>
#include <QFile>
#include <QGuiApplication>
#include <QKeyEvent>
#include <QPainter>
#include <QProcess>
#include <QRasterWindow>
#include <QScreen>
#include <QElapsedTimer>
#include <QImage>
#include <QThread>
#include <QTimer>
#include <QWaylandClientExtension>
#include <linux/input-event-codes.h>
#include <deque>

class FakeInput : public QWaylandClientExtensionTemplate<FakeInput>, public QtWayland::org_kde_kwin_fake_input
{
public:
    FakeInput() : QWaylandClientExtensionTemplate(4) { initialize(); }
};

class Under : public QRasterWindow
{
protected:
    void mousePressEvent(QMouseEvent *e) override
    {
        say("UNDER", QString("press %1,%2").arg(e->position().x()).arg(e->position().y()));
    }
    void mouseReleaseEvent(QMouseEvent *) override { say("UNDER", "release"); }
    void keyPressEvent(QKeyEvent *) override { say("UNDER", "key"); }
    void focusOutEvent(QFocusEvent *) override { say("UNDER", "LOST FOCUS"); }
    void paintEvent(QPaintEvent *) override { QPainter(this).fillRect(QRect(QPoint(), size()), Qt::darkGray); }
};

// Saves the right screen edge every 20 ms, to see what the compositor makes of a short moment.
void burst(const QString &prefix, int count, int screenWidth)
{
    QDBusInterface kwin("org.kde.KWin", "/org/kde/KWin/ScreenShot2", "org.kde.KWin.ScreenShot2");
    QElapsedTimer clock;
    clock.start();
    for (int i = 0; i < count; ++i) {
        while (clock.elapsed() < i * 20) QThread::msleep(1);
        const qint64 at = clock.elapsed();
        QFile file(prefix + ".raw");
        if (!file.open(QIODevice::ReadWrite | QIODevice::Truncate)) return;
        const QDBusReply<QVariantMap> reply = kwin.call("CaptureArea", screenWidth - 520, 80, 520u, 260u,
            QVariantMap(), QVariant::fromValue(QDBusUnixFileDescriptor(file.handle())));
        if (!reply.isValid()) { say("BURST", reply.error().message()); return; }
        const QVariantMap m = reply.value();
        const qint64 size = qint64(m["stride"].toUInt()) * m["height"].toUInt();
        QByteArray data;
        for (int n = 0; n < 200 && file.size() < size; ++n) QThread::msleep(1);
        file.seek(0);
        data = file.readAll();
        if (data.size() < size) { say("BURST", "short read"); return; }
        QImage(reinterpret_cast<const uchar *>(data.constData()), m["width"].toUInt(), m["height"].toUInt(),
            m["stride"].toUInt(), QImage::Format(m["format"].toUInt())).save(QString("%1-%2.png").arg(prefix).arg(at, 5, 10, QChar('0')));
    }
}

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    Under under;
    under.setFlags(Qt::FramelessWindowHint);
    under.showMaximized();
    FakeInput input;

    std::deque<std::pair<int, std::function<void()>>> steps;
    const auto then = [&](int waitMs, std::function<void()> f) { steps.emplace_back(waitMs, std::move(f)); };
    const auto title = [&](QString t) { then(1100, [t] { say("----", t); }); };
    const auto move = [&](int wait, double x, double y) {
        then(wait, [&, x, y] { input.pointer_motion_absolute(wl_fixed_from_double(x), wl_fixed_from_double(y)); });
    };
    const auto click = [&](int wait) {
        then(wait, [&] { input.button(BTN_LEFT, 1); input.button(BTN_LEFT, 0); });
    };
    const auto key = [&](int wait) {
        then(wait, [&] { input.keyboard_key(KEY_A, 1); input.keyboard_key(KEY_A, 0); });
    };

    const QSize screen = app.primaryScreen()->size();
    const double edge = screen.width() - 0.5, height = screen.height() * 0.25, middle = screen.width() / 2.0;
    then(900, [&] {
        input.authenticate("probe", "test");
        say("----", QString("screen %1x%2 dpr %3 input=%4").arg(screen.width()).arg(screen.height()).arg(app.primaryScreen()->devicePixelRatio()).arg(input.isActive()));
    });
    move(50, middle, height); click(50); key(50);
    if (app.arguments().size() > 1) {
        // Custom run: wait:ms  move:right,y (distance from the right edge)  click  wheel:down  key  type:text  enter  full  max  say:text  shot:file
        for (const QString &step : app.arguments().mid(1)) {
            const QString verb = step.section(':', 0, 0), rest = step.section(':', 1);
            if (verb == "wait") then(rest.toInt(), [] {});
            else if (verb == "move") move(5, screen.width() - 0.5 - rest.section(',', 0, 0).toDouble(), rest.section(',', 1).toDouble());
            else if (verb == "click") click(5);
            else if (verb == "down") then(5, [&] { input.button(BTN_LEFT, 1); });
            else if (verb == "up") then(5, [&] { input.button(BTN_LEFT, 0); });
            else if (verb == "key") key(5);
            else if (verb == "press") then(40, [&, rest] { input.keyboard_key(rest.toInt(), 1); input.keyboard_key(rest.toInt(), 0); });
            else if (verb == "wheel") then(5, [&, rest] { input.axis(0, wl_fixed_from_double(rest.toDouble())); });
            else if (verb == "type") {  // lower case letters
                for (const QChar letter : rest) {
                    static const QString order = "qwertyuiop\n\n\n\nasdfghjkl\n\n\n\n\nzxcvbnm";  // key codes follow the rows
                    const int code = KEY_Q + order.indexOf(letter);
                    then(40, [&, code] { input.keyboard_key(code, 1); input.keyboard_key(code, 0); });
                }
            }
            else if (verb == "enter") then(5, [&] { input.keyboard_key(KEY_ENTER, 1); input.keyboard_key(KEY_ENTER, 0); });
            else if (verb == "full") then(5, [&] { under.showFullScreen(); });
            else if (verb == "max") then(5, [&] { under.showMaximized(); });
            else if (verb == "say") then(5, [rest] { say("----", rest); });
            else if (verb == "sh") then(5, [rest] { QProcess::startDetached("sh", {"-c", QString(rest).replace('+', ' ')}); }); // + stands for a space
            else if (verb == "burst") then(1, [&screen, rest] { burst(rest.section(',', 0, 0), rest.section(',', 1).toInt(), screen.width()); });
            else if (verb == "shot") then(5, [rest] { QProcess::startDetached("spectacle", {"-b", "-n", "-f", "-o", rest}); });
        }
        steps.emplace_back(1500, [&] { app.quit(); });
    } else {
    title("1 passing by: no show");            move(10, edge, height); move(60, middle, height);
    title("2 click edge after 30ms: UNDER");   move(10, edge, height); click(30); move(20, middle, height);
    title("3 click edge after 100ms: UNDER");  move(10, edge, height); click(100); move(20, middle, height);
    title("4 rest on edge: show, key stays UNDER"); move(10, edge, height); key(700);
    title("5 click the shape: BOX, key UNDER"); move(10, edge - 40, height); click(80); key(80);
    title("6 click beside the shape: UNDER");  move(10, edge - 130, height); click(80);
    title("7 left: hide; edge lower down: no show"); move(10, middle, height); move(700, edge, screen.height() * 0.75);
    title("8 drag along the edge for 0.8s: no show, UNDER gets press and release");
    move(10, edge, height); then(30, [&] { input.button(BTN_LEFT, 1); });
    for (int i = 0; i < 16; ++i) move(50, edge, height - 40 + i * 5);
    then(10, [&] { input.button(BTN_LEFT, 0); }); move(5, middle, height);
    title("9 fullscreen while shown: click UNDER"); move(10, edge, height); then(600, [&] { under.showFullScreen(); });
    move(400, edge - 40, height); click(80); move(50, middle, height); then(600, [&] { under.showMaximized(); });
    title("10 fullscreen: no show, click UNDER"); move(10, middle, height);
    then(200, [&] { under.showFullScreen(); });
    move(600, edge, height); then(500, [&] { input.pointer_motion_absolute(wl_fixed_from_double(edge - 40), wl_fixed_from_double(height)); }); click(100);
    then(1200, [&] { app.quit(); });
    }

    std::function<void()> next = [&] {
        if (steps.empty())
            return;
        auto [wait, f] = steps.front();
        steps.pop_front();
        QTimer::singleShot(wait, Qt::PreciseTimer, &app, [&, f] { f(); next(); });
    };
    next();
    return app.exec();
}
