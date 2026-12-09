// The ten reference animations of bench/animations/README.md in Flutter.
//   flutter_anims --screen NAME
// `step` + 1 every 1500 ms. With ANIM_SECONDS set, prints one JSON line with
// every frame ([ms since start, build + raster ms]) and exits.
import 'dart:async';
import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/physics.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/widgets.dart';

const bg = Color(0xFF0C0F14);
const panel = Color(0xFF151A22);
const line = Color(0xFF232A35);
const textC = Color(0xFFE8ECF2);
const accent = Color(0xFF2FD6A3);
// CSS easings (README.md uses CSS names)
const easeInOut = Cubic(0.42, 0.0, 0.58, 1.0);
const easeOut = Cubic(0.0, 0.0, 0.58, 1.0);
final snappy = SpringDescription(mass: 1, stiffness: 300, damping: 22);
final bouncy = SpringDescription(mass: 1, stiffness: 180, damping: 10);
const screens = ['Gauge', 'List', 'Page', 'Card', 'Spring', 'Cascade', 'Ring', 'Toast', 'Chart', 'Theme'];

void main(List<String> args) {
  WidgetsFlutterBinding.ensureInitialized();
  final i = args.indexOf('--screen');
  final name = i >= 0 && i + 1 < args.length ? args[i + 1] : '';
  if (!screens.contains(name)) {
    stderr.writeln('usage: flutter_anims --screen ${screens.join('|')}');
    exit(2);
  }
  final startUs = DateTime.now().microsecondsSinceEpoch;
  final step = ValueNotifier<int>(0);
  Timer.periodic(const Duration(milliseconds: 1500), (_) => step.value++);
  final seconds = double.tryParse(Platform.environment['ANIM_SECONDS'] ?? '');
  if (seconds != null) {
    final frames = <String>[];
    SchedulerBinding.instance.addTimingsCallback((timings) {
      for (final t in timings) {
        final at = (t.timestampInMicroseconds(ui.FramePhase.rasterFinishWallTime) - startUs) / 1000.0;
        final ms = (t.buildDuration.inMicroseconds + t.rasterDuration.inMicroseconds) / 1000.0;
        frames.add('[${at.toStringAsFixed(3)},${ms.toStringAsFixed(3)}]');
      }
    });
    // timings arrive in batches: wait a little past the end for the last ones
    Timer(Duration(milliseconds: (seconds * 1000).round() + 1200), () {
      stdout.writeln('{"mode":"anim","toolkit":"flutter","screen":"$name","frames":[${frames.join(',')}]}');
      exit(0);
    });
  }
  runApp(Directionality(
    textDirection: TextDirection.ltr,
    child: DefaultTextStyle(
      style: const TextStyle(fontFamily: 'Inter', color: textC),
      child: Container(
        color: bg,
        child: ValueListenableBuilder<int>(valueListenable: step, builder: (_, s, _) => screen(name, s)),
      ),
    ),
  ));
}

Widget screen(String name, int step) {
  final odd = step % 2 == 1;
  switch (name) {
    case 'Gauge':
      return Tweened(to: odd ? 0.9 : 0.1, ms: 800, curve: easeInOut, child: (v) => CustomPaint(painter: ArcPainter.gauge(v)));
    case 'List':
      return Stack(children: [
        Tweened(
          to: odd ? 1 : 0,
          ms: odd ? 300 : 0,
          curve: easeOut,
          child: (f) => Positioned(left: 40, top: 70 - 20 * (1 - f), child: Opacity(opacity: f, child: box(720, 50, 8, accent))),
        ),
        for (var i = 0; i < 6; i++)
          Tweened(
            to: odd ? 60 : 0,
            ms: 300,
            curve: easeOut,
            child: (s) => Positioned(left: 40, top: 70 + i * 60 + s, child: box(720, 50, 8, panel)),
          ),
      ]);
    case 'Page':
      return Tweened(
        to: odd ? -800 : 0,
        ms: 400,
        curve: easeInOut,
        child: (x) => Stack(children: [
          Positioned(left: x, top: 0, child: box(800, 480, 0, panel)),
          Positioned(left: x + 800, top: 0, child: box(800, 480, 0, accent)),
        ]),
      );
    case 'Card':
      return Sprung(
        to: odd ? 1 : 0,
        spring: snappy,
        child: (k) => Stack(children: [
          Positioned(
            left: 100,
            top: 80,
            child: Container(
              width: 200 + 400 * k,
              height: 120 + 200 * k,
              decoration: BoxDecoration(color: panel, borderRadius: BorderRadius.circular(16), border: Border.all(color: line)),
            ),
          ),
        ]),
      );
    case 'Spring':
      return Sprung(
        to: odd ? 640 : 100,
        spring: bouncy,
        child: (x) => Stack(children: [Positioned(left: x, top: 210, child: box(60, 60, 30, accent))]),
      );
    case 'Cascade':
      return Stack(children: [
        for (var i = 0; i < 8; i++)
          Tweened(
            to: odd ? 1 : 0,
            ms: 200 + 60 * i,
            curve: Curves.linear,
            child: (a) => Positioned(left: 40.0 + i * 92, top: 200, child: box(80, 80, 12, accent.withValues(alpha: a))),
          ),
      ]);
    case 'Ring':
      return Tweened(to: odd ? 1 : 0, ms: 1000, curve: Curves.linear, child: (p) => CustomPaint(painter: ArcPainter.ring(p)));
    case 'Toast':
      return Stack(children: [ToastBox(shown: odd)]);
    case 'Chart':
      return Stack(children: [
        for (var i = 0; i < 12; i++)
          Tweened(
            to: 20 + 300 * (math.sin((step * 37 + i * 53) * math.pi / 180)).abs(),
            ms: 400,
            curve: easeInOut,
            child: (h) => Positioned(left: 60.0 + i * 58, top: 420 - h, child: box(40, h, 4, accent)),
          ),
      ]);
    default: // Theme
      final d = Duration(milliseconds: 300);
      return AnimatedContainer(
        duration: d,
        color: odd ? const Color(0xFFF4F6FA) : bg,
        child: Stack(children: [
          for (var i = 0; i < 6; i++)
            Positioned(
              left: 40.0 + (i % 3) * 250,
              top: 60.0 + (i ~/ 3) * 190,
              child: AnimatedContainer(
                duration: d,
                width: 220,
                height: 160,
                padding: const EdgeInsets.all(20),
                alignment: Alignment.topLeft,
                decoration: BoxDecoration(color: odd ? const Color(0xFFFFFFFF) : panel, borderRadius: BorderRadius.circular(14)),
                child: AnimatedDefaultTextStyle(
                  duration: d,
                  style: TextStyle(fontFamily: 'Inter', fontSize: 18, fontWeight: FontWeight.w600, color: odd ? bg : textC),
                  child: Text('Panel ${i + 1}'),
                ),
              ),
            ),
        ]),
      );
  }
}

Widget box(double w, double h, double r, Color c) =>
    Container(width: w, height: h, decoration: BoxDecoration(color: c, borderRadius: BorderRadius.circular(r)));

/// A number that eases to `to` over `ms` whenever `to` changes.
class Tweened extends StatelessWidget {
  const Tweened({super.key, required this.to, required this.ms, required this.curve, required this.child});
  final double to;
  final int ms;
  final Curve curve;
  final Widget Function(double) child;
  @override
  Widget build(BuildContext context) => TweenAnimationBuilder<double>(
        tween: Tween(end: to),
        duration: Duration(milliseconds: ms),
        curve: curve,
        builder: (_, v, _) => child(v),
      );
}

/// A number that follows `to` with a spring, keeping its velocity.
class Sprung extends StatefulWidget {
  const Sprung({super.key, required this.to, required this.spring, required this.child});
  final double to;
  final SpringDescription spring;
  final Widget Function(double) child;
  @override
  State<Sprung> createState() => _SprungState();
}

class _SprungState extends State<Sprung> with SingleTickerProviderStateMixin {
  late final AnimationController c = AnimationController.unbounded(vsync: this, value: widget.to);
  @override
  void didUpdateWidget(Sprung old) {
    super.didUpdateWidget(old);
    if (old.to != widget.to) {
      c.animateWith(SpringSimulation(widget.spring, c.value, widget.to, c.velocity));
    }
  }

  @override
  void dispose() {
    c.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnimatedBuilder(animation: c, builder: (_, _) => widget.child(c.value));
}

/// Enters with fade + slide up 40 (250 ms), leaves with a fade in place (200 ms).
class ToastBox extends StatefulWidget {
  const ToastBox({super.key, required this.shown});
  final bool shown;
  @override
  State<ToastBox> createState() => _ToastState();
}

class _ToastState extends State<ToastBox> with TickerProviderStateMixin {
  late final AnimationController enter = AnimationController(vsync: this, duration: const Duration(milliseconds: 250));
  late final AnimationController leave =
      AnimationController(vsync: this, duration: const Duration(milliseconds: 200), value: 1);
  @override
  void didUpdateWidget(ToastBox old) {
    super.didUpdateWidget(old);
    if (widget.shown && !old.shown) enter.forward(from: 0);
    if (!widget.shown && old.shown) leave.forward(from: 0);
  }

  @override
  void dispose() {
    enter.dispose();
    leave.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AnimatedBuilder(
        animation: Listenable.merge([enter, leave]),
        builder: (_, _) {
          final e = easeOut.transform(enter.value);
          final opacity = widget.shown ? e : 1 - easeOut.transform(leave.value);
          final dy = widget.shown ? 40 * (1 - e) : 0.0;
          return Positioned(
            left: 220,
            top: 400 + dy,
            child: Opacity(
              opacity: opacity,
              child: Container(
                width: 360,
                height: 56,
                padding: const EdgeInsets.only(left: 20),
                alignment: Alignment.centerLeft,
                decoration: BoxDecoration(color: panel, borderRadius: BorderRadius.circular(12), border: Border.all(color: line)),
                child: const Text('Saved', style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600)),
              ),
            ),
          );
        },
      );
}

/// Arcs in screen angles (clockwise from +x), like Glidepane's `arc()`.
class ArcPainter extends CustomPainter {
  ArcPainter.gauge(double v)
      : arcs = [(150, 20, 135, 270, line, true), (150, 20, 135, v * 270, accent, true)];
  ArcPainter.ring(double p)
      : arcs = [(120, 16, 0, 360, line, false), (120, 16, 270, p * 360, accent, true)];
  final List<(double, double, double, double, Color, bool)> arcs;
  @override
  void paint(Canvas canvas, Size size) {
    for (final (r, w, from, sweep, color, round) in arcs) {
      if (sweep <= 0.01) continue;
      final paint = Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = w
        ..strokeCap = round ? StrokeCap.round : StrokeCap.butt
        ..color = color;
      canvas.drawArc(Rect.fromCircle(center: const Offset(400, 240), radius: r), from * math.pi / 180,
          sweep * math.pi / 180, false, paint);
    }
  }

  @override
  bool shouldRepaint(ArcPainter old) => true;
}
