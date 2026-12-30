#pragma once
#include <QDateTime>
#include <QString>
#include <cstdio>
inline void say(const char *who, const QString &what)
{
    std::printf("%lld %-5s %s\n", static_cast<long long>(QDateTime::currentMSecsSinceEpoch()), who, qPrintable(what));
    std::fflush(stdout);
}
