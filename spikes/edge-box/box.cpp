// Throwaway experiment: a plain box standing in for the pet at the right screen edge.
// Modes: strip = always-on 1px trigger; yield = trigger that steps aside once touched;
//        unmap = same, but hides the trigger instead of emptying its input region;
//        kde = KDE's own screen edge protocol.
#include "log.h"
#include <functional>
#include "qwayland-kde-screen-edge-v1.h"
#include <LayerShellQt/Window>
#include <QGuiApplication>
#include <QPainter>
#include <QRasterWindow>
#include <QScreen>
#include <QTimer>
#include <QWaylandClientExtension>

constexpr int Size = 160;
constexpr int DwellMs = 150;
constexpr int LeaveMs = 400;

static int topMargin(const QScreen *screen)
{
    return qRound(screen->geometry().height() * 0.25 - Size / 2.0);
}

static void anchorRight(QWindow *window, const QSize &size, int top)
{
    window->setFlags(Qt::FramelessWindowHint | Qt::WindowDoesNotAcceptFocus);
    window->resize(size);
    using Layer = LayerShellQt::Window;
    auto *layer = Layer::get(window);
    layer->setAnchors(Layer::Anchors(Layer::AnchorRight | Layer::AnchorTop));
    layer->setMargins(QMargins(0, top, 0, 0));
    layer->setDesiredSize(size);
    layer->setLayer(Layer::LayerTop);
    layer->setExclusiveZone(-1);
    layer->setKeyboardInteractivity(Layer::KeyboardInteractivityNone);
    layer->setActivateOnShow(false);
}

class Surface : public QRasterWindow
{
public:
    explicit Surface(QString name, QColor color)
        : m_name(std::move(name)), m_color(color)
    {
        QSurfaceFormat format;
        format.setAlphaBufferSize(8);
        setFormat(format);
    }
    std::function<void()> entered = [] {};
    std::function<void()> left = [] {};

protected:
    bool event(QEvent *e) override
    {
        if (e->type() == QEvent::Enter) {
            say("BOX", m_name + " enter");
            entered();
        } else if (e->type() == QEvent::Leave) {
            say("BOX", m_name + " leave");
            left();
        } else if (e->type() == QEvent::FocusIn) {
            say("BOX", m_name + " STOLE FOCUS");
        }
        return QRasterWindow::event(e);
    }
    void mousePressEvent(QMouseEvent *) override { say("BOX", m_name + " press"); }
    void paintEvent(QPaintEvent *) override
    {
        QPainter p(this);
        p.setCompositionMode(QPainter::CompositionMode_Source);
        p.fillRect(QRect(QPoint(), size()), Qt::transparent);
        if (m_color.alpha())
            p.fillRect(mask().boundingRect(), m_color);
    }

private:
    QString m_name;
    QColor m_color;
};

class EdgeManager : public QWaylandClientExtensionTemplate<EdgeManager>, public QtWayland::kde_screen_edge_manager_v1
{
public:
    EdgeManager() : QWaylandClientExtensionTemplate(1) { initialize(); }
};

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    const QString mode = app.arguments().value(1, "yield");
    const int top = topMargin(app.primaryScreen());

    Surface box("box", QColor(250, 190, 200));
    anchorRight(&box, {Size, Size}, top);
    box.setMask(QRect(60, 20, 100, 120)); // the pet's shape: the rest must let clicks through

    QTimer hide;
    hide.setSingleShot(true);
    hide.setInterval(LeaveMs);
    box.entered = [&] { hide.stop(); };
    box.left = [&] { hide.start(); };

    if (mode == "kde") {
        EdgeManager manager;
        box.show();
        struct wl_surface *surface = nullptr;
        QtWayland::kde_auto_hide_screen_edge_v1 edge;
        QTimer::singleShot(300, &app, [&] {
            surface = reinterpret_cast<wl_surface *>(box.winId()) /* Qt 6 returns the wl_surface here */;
            say("BOX", QString("kde edge active=%1 surface=%2").arg(manager.isActive()).arg(surface != nullptr));
            edge.init(manager.get_auto_hide_screen_edge(EdgeManager::border_right, surface));
            edge.activate();
        });
        QObject::connect(&hide, &QTimer::timeout, &app, [&] {
            say("BOX", "hide");
            edge.activate();
        });
        return app.exec();
    }

    Surface strip("strip", Qt::transparent);
    anchorRight(&strip, {1, Size}, top);
    const QRegion everywhere(0, 0, 1, Size);
    const QRegion nowhere(-10, -10, 1, 1); // an empty mask would mean "no mask"
    strip.setMask(everywhere);
    strip.show();

    const auto wake = [&] {
        say("BOX", "show");
        box.show();
        hide.start(); // in case the pointer is not over the shape
    };
    QTimer dwell;
    dwell.setSingleShot(true);
    dwell.setInterval(DwellMs);
    const auto arm = [&](bool on) {
        if (mode == "unmap")
            strip.setVisible(on);
        else
            strip.setMask(on ? everywhere : nowhere);
        strip.update(); // a repaint is what commits the new region
    };
    bool confirming = false;
    QObject::connect(&dwell, &QTimer::timeout, &app, [&] {
        if (mode == "strip")
            return wake();
        if (confirming) {
            confirming = false; // re-armed and nobody was there: just passing by
            return;
        }
        confirming = true;
        arm(true); // still resting there? then this brings a second enter
        dwell.start();
    });
    strip.entered = [&] {
        if (box.isVisible())
            return;
        if (confirming) {
            confirming = false;
            dwell.stop();
            wake();
        } else {
            dwell.start();
        }
        if (mode != "strip")
            QTimer::singleShot(0, &app, [&] { arm(false); });
    };
    strip.left = [&] {
        if (mode == "strip")
            dwell.stop();
    };
    QObject::connect(&hide, &QTimer::timeout, &app, [&] {
        say("BOX", "hide");
        box.hide();
        arm(true);
    });
    return app.exec();
}
