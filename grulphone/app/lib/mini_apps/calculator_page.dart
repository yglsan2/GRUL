import 'package:flutter/material.dart';

/// Calculatrice embarquée (fallback quand aucune app calculatrice n'est installée).
class CalculatorPage extends StatefulWidget {
  const CalculatorPage({super.key});

  @override
  State<CalculatorPage> createState() => _CalculatorPageState();
}

class _CalculatorPageState extends State<CalculatorPage> {
  String _expr = '';
  String _result = '0';

  void _tap(String label) {
    setState(() {
      if (label == 'C') {
        _expr = '';
        _result = '0';
        return;
      }
      if (label == '=') {
        _result = _evaluate(_expr);
        _expr = _result == 'Erreur' ? '' : _result;
        return;
      }
      if (label == '⌫') {
        _expr = _expr.isEmpty ? '' : _expr.substring(0, _expr.length - 1);
        return;
      }
      _expr += label;
    });
  }

  static String _evaluate(String expr) {
    try {
      final tokens = _tokenize(expr.replaceAll('×', '*').replaceAll('÷', '/').replaceAll('−', '-'));
      final rpn = _toRpn(tokens);
      final val = _evalRpn(rpn);
      if (val.isNaN || val.isInfinite) return 'Erreur';
      return val == val.truncateToDouble() ? val.toInt().toString() : val.toStringAsPrecision(12);
    } catch (_) {
      return 'Erreur';
    }
  }

  static List<String> _tokenize(String s) {
    final out = <String>[];
    final buf = StringBuffer();
    for (final ch in s.characters) {
      if ('0123456789.'.contains(ch)) {
        buf.write(ch);
      } else if ('+-*/'.contains(ch)) {
        if (buf.isNotEmpty) {
          out.add(buf.toString());
          buf.clear();
        }
        out.add(ch);
      }
    }
    if (buf.isNotEmpty) out.add(buf.toString());
    return out;
  }

  static List<String> _toRpn(List<String> tokens) {
    final out = <String>[];
    final ops = <String>[];
    const prec = {'+': 1, '-': 1, '*': 2, '/': 2};
    for (final t in tokens) {
      if (double.tryParse(t) != null) {
        out.add(t);
      } else if (prec.containsKey(t)) {
        while (ops.isNotEmpty && prec[ops.last]! >= prec[t]!) {
          out.add(ops.removeLast());
        }
        ops.add(t);
      }
    }
    while (ops.isNotEmpty) {
      out.add(ops.removeLast());
    }
    return out;
  }

  static double _evalRpn(List<String> rpn) {
    final stack = <double>[];
    for (final t in rpn) {
      final n = double.tryParse(t);
      if (n != null) {
        stack.add(n);
      } else {
        final b = stack.removeLast();
        final a = stack.removeLast();
        switch (t) {
          case '+':
            stack.add(a + b);
          case '-':
            stack.add(a - b);
          case '*':
            stack.add(a * b);
          case '/':
            stack.add(a / b);
        }
      }
    }
    return stack.isEmpty ? 0 : stack.last;
  }

  @override
  Widget build(BuildContext context) {
    const keys = [
      'C', '⌫', '÷', '×',
      '7', '8', '9', '−',
      '4', '5', '6', '+',
      '1', '2', '3', '=',
      '0', '.', '(', ')',
    ];
    return Scaffold(
      appBar: AppBar(title: const Text('Calculatrice')),
      body: Column(
        children: [
          Expanded(
            flex: 2,
            child: Container(
              alignment: Alignment.bottomRight,
              padding: const EdgeInsets.all(20),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.end,
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  Text(_expr, style: const TextStyle(fontSize: 22, color: Colors.grey), maxLines: 2, overflow: TextOverflow.ellipsis),
                  Text(_result, style: const TextStyle(fontSize: 44, fontWeight: FontWeight.bold)),
                ],
              ),
            ),
          ),
          Expanded(
            flex: 5,
            child: GridView.count(
              crossAxisCount: 4,
              padding: const EdgeInsets.all(8),
              mainAxisSpacing: 8,
              crossAxisSpacing: 8,
              children: keys.map((k) {
                final isOp = '÷×−+='.contains(k);
                return ElevatedButton(
                  onPressed: () => _tap(k),
                  style: ElevatedButton.styleFrom(
                    shape: const CircleBorder(),
                    backgroundColor: isOp ? Theme.of(context).colorScheme.primaryContainer : null,
                  ),
                  child: Text(k, style: const TextStyle(fontSize: 20)),
                );
              }).toList(),
            ),
          ),
        ],
      ),
    );
  }
}
