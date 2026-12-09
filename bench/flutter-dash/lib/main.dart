// Kadran spike: the reference dashboard in Flutter (same layout and
// simulation as the Slint version).
import 'dart:async';
import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

const bg = Color(0xFF0C0F14);
const panel = Color(0xFF151A22);
const line = Color(0xFF232A35);
const textC = Color(0xFFE8ECF2);
const dim = Color(0xFF8591A3);
const accent = Color(0xFF2FD6A3);
const warn = Color(0xFFFFB547);
const danger = Color(0xFFFF5D5D);

class Sim {
  int tick = 0;
  final List<double> samples = [];
  Sim() {
    for (var i = 0; i < 120; i++) {
      step();
    }
  }
  void step() {
    tick++;
    final t = tick * 0.033;
    final v = 0.5 + 0.28 * math.sin(t * 1.7) + 0.14 * math.sin(t * 4.3) + 0.06 * math.sin(t * 11.0);
    samples.add(v.clamp(0.02, 0.98));
    if (samples.length > 120) samples.removeAt(0);
  }

  double get rpm => 0.5 + 0.42 * math.sin((tick ~/ 36) * 2.1);
}

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  final launch = int.tryParse(Platform.environment['LAUNCH_EPOCH_US'] ?? '');
  final frames = int.tryParse(Platform.environment['BENCH_FRAMES'] ?? '') ?? 0;
  var first = true;
  final build = <double>[], raster = <double>[], total = <double>[];
  SchedulerBinding.instance.addTimingsCallback((timings) {
    for (final t in timings) {
      if (first) {
        first = false;
        if (launch != null) {
          final ms = (t.timestampInMicroseconds(ui.FramePhase.rasterFinishWallTime) - launch) / 1000.0;
          stdout.writeln('{"first_frame_ms":${ms.toStringAsFixed(1)}}');
        }
      }
      build.add(t.buildDuration.inMicroseconds / 1000.0);
      raster.add(t.rasterDuration.inMicroseconds / 1000.0);
      total.add((t.buildDuration.inMicroseconds + t.rasterDuration.inMicroseconds) / 1000.0);
    }
    if (frames > 0 && total.length >= frames + 30) {
      String stats(List<double> all) {
        final v = all.sublist(30)..sort();
        double pick(double q) => v[((v.length - 1) * q).floor()];
        return '{"median_ms":${pick(0.5).toStringAsFixed(3)},"p99_ms":${pick(0.99).toStringAsFixed(3)},"max_ms":${pick(1.0).toStringAsFixed(3)}}';
      }

      stdout.writeln('{"mode":"window","frames":$frames,"build":${stats(build)},"raster":${stats(raster)},"render":${stats(total)}}');
      exit(0);
    }
  });
  runApp(const App());
}

class App extends StatelessWidget {
  const App({super.key});
  @override
  Widget build(BuildContext context) => MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: ThemeData(fontFamily: 'Inter', scaffoldBackgroundColor: bg, splashFactory: NoSplash.splashFactory),
        home: const Dashboard(),
      );
}

class Dashboard extends StatefulWidget {
  const Dashboard({super.key});
  @override
  State<Dashboard> createState() => _DashboardState();
}

class _DashboardState extends State<Dashboard> {
  final sim = Sim();
  bool running = true;
  late final Timer timer;

  @override
  void initState() {
    super.initState();
    timer = Timer.periodic(const Duration(milliseconds: 33), (_) => setState(sim.step));
  }

  @override
  void dispose() {
    timer.cancel();
    super.dispose();
  }

  void action(String name) {
    stdout.writeln('{"action":"$name"}');
    if (name == 'toggle') setState(() => running = !running);
  }

  @override
  Widget build(BuildContext context) {
    final t = sim.tick * 0.033;
    return Scaffold(
      body: Center(
        child: SizedBox(
          width: 800,
          height: 480,
          child: Stack(children: [
            Positioned(left: 0, top: 0, width: 800, height: 48, child: StatusBar(running: running)),
            Positioned(left: 20, top: 64, width: 290, height: 316, child: Gauge(value: sim.rpm)),
            Positioned(left: 326, top: 64, width: 146, height: 84, child: Tile('Temperature', (68.0 + 1.5 * math.sin(t * 0.4)).toStringAsFixed(1), '°C')),
            Positioned(left: 484, top: 64, width: 146, height: 84, child: Tile('Pressure', (4.2 + 0.2 * math.sin(t * 0.9)).toStringAsFixed(1), 'bar')),
            Positioned(left: 642, top: 64, width: 138, height: 84, child: Tile('Output', '1 ${284 + sim.tick ~/ 30}', 'pcs', tone: accent)),
            Positioned(left: 326, top: 160, width: 454, height: 220, child: Chart(samples: List.of(sim.samples))),
            Positioned(left: 20, top: 396, width: 181, height: 64, child: ActionButton(running ? 'Pause' : 'Start', primary: true, onTap: () => action('toggle'))),
            Positioned(left: 213, top: 396, width: 181, height: 64, child: ActionButton('Recipe', onTap: () => action('recipe'))),
            Positioned(left: 406, top: 396, width: 181, height: 64, child: ActionButton('Alarms', onTap: () => action('alarms'))),
            Positioned(left: 599, top: 396, width: 181, height: 64, child: ActionButton('Stop', primary: true, tone: danger, onTap: () => action('stop'))),
          ]),
        ),
      ),
    );
  }
}

BoxDecoration card() => BoxDecoration(color: panel, borderRadius: BorderRadius.circular(14), border: Border.all(color: line));

class StatusBar extends StatelessWidget {
  final bool running;
  const StatusBar({super.key, required this.running});
  @override
  Widget build(BuildContext context) {
    final tone = running ? accent : warn;
    return Container(
      decoration: const BoxDecoration(border: Border(bottom: BorderSide(color: line))),
      padding: const EdgeInsets.symmetric(horizontal: 20),
      child: Row(children: [
        const Text('Line 3 · Spindle A', style: TextStyle(color: textC, fontSize: 16, fontWeight: FontWeight.w600)),
        const Spacer(),
        Container(
          width: 96,
          height: 26,
          padding: const EdgeInsets.only(left: 10),
          decoration: BoxDecoration(color: running ? const Color(0xFF12352B) : const Color(0xFF3A2A12), borderRadius: BorderRadius.circular(13)),
          child: Row(children: [
            Container(width: 8, height: 8, decoration: BoxDecoration(color: tone, shape: BoxShape.circle)),
            const SizedBox(width: 7),
            Text(running ? 'Running' : 'Paused', style: TextStyle(color: tone, fontSize: 12, fontWeight: FontWeight.w600)),
          ]),
        ),
        const SizedBox(width: 10),
        const Text('14:32', style: TextStyle(color: dim, fontSize: 14)),
      ]),
    );
  }
}

class Tile extends StatelessWidget {
  final String label, value, unit;
  final Color tone;
  const Tile(this.label, this.value, this.unit, {super.key, this.tone = textC});
  @override
  Widget build(BuildContext context) => Container(
        decoration: card(),
        padding: const EdgeInsets.all(14),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Text(label, style: const TextStyle(color: dim, fontSize: 12, fontWeight: FontWeight.w500)),
          const Spacer(),
          Row(crossAxisAlignment: CrossAxisAlignment.baseline, textBaseline: TextBaseline.alphabetic, children: [
            Text(value, style: TextStyle(color: tone, fontSize: 26, fontWeight: FontWeight.w600, height: 1.0)),
            const SizedBox(width: 5),
            Text(unit, style: const TextStyle(color: dim, fontSize: 13)),
          ]),
        ]),
      );
}

class ActionButton extends StatefulWidget {
  final String text;
  final bool primary;
  final Color tone;
  final VoidCallback onTap;
  const ActionButton(this.text, {super.key, this.primary = false, this.tone = accent, required this.onTap});
  @override
  State<ActionButton> createState() => _ActionButtonState();
}

class _ActionButtonState extends State<ActionButton> {
  bool pressed = false;
  @override
  Widget build(BuildContext context) {
    final base = widget.primary ? widget.tone : panel;
    final down = widget.primary ? Color.lerp(widget.tone, Colors.black, 0.2)! : line;
    return GestureDetector(
      onTapDown: (_) => setState(() => pressed = true),
      onTapCancel: () => setState(() => pressed = false),
      onTapUp: (_) {
        setState(() => pressed = false);
        widget.onTap();
      },
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 120),
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: pressed ? down : base,
          borderRadius: BorderRadius.circular(12),
          border: Border.all(color: widget.primary ? Colors.transparent : line),
        ),
        child: Text(widget.text, style: TextStyle(color: widget.primary ? const Color(0xFF06231A) : textC, fontSize: 15, fontWeight: FontWeight.w600)),
      ),
    );
  }
}

class Gauge extends StatelessWidget {
  final double value;
  const Gauge({super.key, required this.value});
  @override
  Widget build(BuildContext context) => Container(
        decoration: card(),
        child: TweenAnimationBuilder<double>(
          tween: Tween(end: value),
          duration: const Duration(milliseconds: 1000),
          curve: Curves.easeInOut,
          builder: (context, shown, _) => Stack(children: [
            Positioned(left: 30, top: 22, width: 230, height: 230, child: CustomPaint(painter: GaugePainter(shown))),
            Positioned(left: 0, right: 0, top: 22 + 78, child: Text('${(shown * 3000).round()}', textAlign: TextAlign.center, style: const TextStyle(color: textC, fontSize: 44, fontWeight: FontWeight.w700, height: 1.2))),
            const Positioned(left: 0, right: 0, top: 22 + 136, child: Text('RPM', textAlign: TextAlign.center, style: TextStyle(color: dim, fontSize: 13, fontWeight: FontWeight.w500))),
            const Positioned(left: 0, right: 0, bottom: 16, child: Text('Spindle speed · limit 3000', textAlign: TextAlign.center, style: TextStyle(color: dim, fontSize: 13))),
          ]),
        ),
      );
}

class GaugePainter extends CustomPainter {
  final double shown;
  GaugePainter(this.shown);
  @override
  void paint(Canvas canvas, Size size) {
    const c = Offset(115, 115);
    final rect = Rect.fromCircle(center: c, radius: 95);
    const start = 135 * math.pi / 180;
    final sweep = shown * 270 * math.pi / 180;
    final tone = shown > 0.85 ? danger : shown > 0.7 ? warn : accent;
    final track = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 16
      ..strokeCap = StrokeCap.round
      ..color = line;
    canvas.drawArc(rect, start, 270 * math.pi / 180, false, track);
    canvas.drawArc(rect, start, sweep, false, track..color = tone);
    final a = start + sweep;
    final dir = Offset(math.cos(a), math.sin(a));
    canvas.drawLine(c + dir * 52, c + dir * 78, Paint()
      ..color = textC
      ..strokeWidth = 3
      ..strokeCap = StrokeCap.round);
  }

  @override
  bool shouldRepaint(GaugePainter old) => old.shown != shown;
}

class Chart extends StatelessWidget {
  final List<double> samples;
  const Chart({super.key, required this.samples});
  @override
  Widget build(BuildContext context) => Container(
        decoration: card(),
        child: Stack(children: [
          const Positioned(left: 16, top: 12, child: Text('Vibration, last 60 s', style: TextStyle(color: dim, fontSize: 12, fontWeight: FontWeight.w500))),
          const Positioned(right: 16, top: 12, child: Text('mm/s', style: TextStyle(color: dim, fontSize: 12))),
          Positioned(left: 16, top: 40, width: 422, height: 164, child: CustomPaint(painter: ChartPainter(samples))),
        ]),
      );
}

class ChartPainter extends CustomPainter {
  final List<double> samples;
  ChartPainter(this.samples);
  @override
  void paint(Canvas canvas, Size size) {
    final grid = Paint()..color = line;
    for (var i = 0; i < 3; i++) {
      canvas.drawRect(Rect.fromLTWH(0, 22.0 + i * 48, size.width, 1), grid);
    }
    final path = Path();
    for (var i = 0; i < samples.length; i++) {
      final x = i * size.width / 119.0, y = size.height - samples[i] * size.height;
      i == 0 ? path.moveTo(x, y) : path.lineTo(x, y);
    }
    final area = Path.from(path)
      ..lineTo(size.width, size.height)
      ..lineTo(0, size.height)
      ..close();
    canvas.drawPath(
        area,
        Paint()
          ..shader = ui.Gradient.linear(Offset.zero, Offset(0, size.height), [const Color(0x552FD6A3), const Color(0x002FD6A3)]));
    canvas.drawPath(
        path,
        Paint()
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2
          ..strokeJoin = StrokeJoin.round
          ..color = accent);
  }

  @override
  bool shouldRepaint(ChartPainter old) => true;
}
