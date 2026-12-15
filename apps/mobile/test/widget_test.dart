import 'package:consttl_mobile/main.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('renders zero-login Luna-parity constTL mobile shell',
      (tester) async {
    await tester.pumpWidget(const ConstTlMobileApp());
    expect(find.text('constTL'), findsOneWidget);
    expect(find.text('Google Gemini'), findsOneWidget);
    expect(find.text('xAI Grok'), findsOneWidget);
    expect(find.text('ORIGINAL'), findsOneWidget);
  });
}
