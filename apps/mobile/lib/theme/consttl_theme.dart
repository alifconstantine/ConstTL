import 'package:flutter/material.dart';

/// constTL visual tokens synced with DESIGN.md (Const Design System / Const Harness):
/// - Studio Monochrome Dark: #161616 canvas, #222222 panels, #2b2b2b fields, #383838 hairlines, #ffffff reading ink
/// - Studio Light: #f8f8f8 canvas, #ffffff panels, #f4f4f6 fields, #e2e2e4 hairlines, #161616 reading ink
/// - Signal Accent: #0066ff (strictly for live signals, switches, active focus)
class ConstTlColors {
  ConstTlColors._();

  static const Color accentPrimary = Color(0xFF0066FF);

  // Dark Mode (Studio Monochrome)
  static const Color darkCanvas = Color(0xFF161616);
  static const Color darkChip = Color(0xFF1B1B1B);
  static const Color darkSurface1 = Color(0xFF222222);
  static const Color darkSurface2 = Color(0xFF2B2B2B);
  static const Color darkSurface3 = Color(0xFF383838);
  static const Color darkBorder = Color(0xFF383838);
  static const Color darkTextBright = Color(0xFFFFFFFF);
  static const Color darkTextPrimary = Color(0xFFD4D4D4);
  static const Color darkTextMuted = Color(0xFF969696);

  // Light Mode (Studio Light)
  static const Color lightCanvas = Color(0xFFF8F8F8);
  static const Color lightChip = Color(0xFFF4F4F6);
  static const Color lightSurface1 = Color(0xFFFFFFFF);
  static const Color lightSurface2 = Color(0xFFF4F4F6);
  static const Color lightSurface3 = Color(0xFFE8E8EC);
  static const Color lightBorder = Color(0xFFE2E2E4);
  static const Color lightTextBright = Color(0xFF161616);
  static const Color lightTextPrimary = Color(0xFF404040);
  static const Color lightTextMuted = Color(0xFF737373);

  static const Color liveRed = Color(0xFFEF4444);
  static const Color readyGreen = Color(0xFF22C55E);
}

class ConstTlTheme {
  ConstTlTheme._();

  static ThemeData dark() {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      scaffoldBackgroundColor: ConstTlColors.darkCanvas,
      colorScheme: const ColorScheme.dark(
        primary: ConstTlColors.darkTextBright,
        secondary: ConstTlColors.accentPrimary,
        surface: ConstTlColors.darkSurface1,
        onPrimary: ConstTlColors.darkCanvas,
        onSurface: ConstTlColors.darkTextBright,
        outline: ConstTlColors.darkBorder,
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: ConstTlColors.darkCanvas,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        foregroundColor: ConstTlColors.darkTextBright,
      ),
      navigationBarTheme: const NavigationBarThemeData(
        backgroundColor: ConstTlColors.darkSurface2,
        surfaceTintColor: Colors.transparent,
        indicatorColor: ConstTlColors.darkSurface3,
        elevation: 0,
      ),
      cardTheme: CardThemeData(
        color: ConstTlColors.darkSurface1,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: ConstTlColors.darkBorder),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: ConstTlColors.darkSurface2,
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.darkBorder),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.darkBorder),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.darkTextMuted),
        ),
      ),
    );
  }

  static ThemeData light() {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      scaffoldBackgroundColor: ConstTlColors.lightCanvas,
      colorScheme: const ColorScheme.light(
        primary: ConstTlColors.lightTextBright,
        secondary: ConstTlColors.accentPrimary,
        surface: ConstTlColors.lightSurface1,
        onPrimary: Colors.white,
        onSurface: ConstTlColors.lightTextBright,
        outline: ConstTlColors.lightBorder,
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: ConstTlColors.lightCanvas,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        foregroundColor: ConstTlColors.lightTextBright,
      ),
      navigationBarTheme: const NavigationBarThemeData(
        backgroundColor: ConstTlColors.lightSurface1,
        surfaceTintColor: Colors.transparent,
        indicatorColor: ConstTlColors.lightSurface3,
        elevation: 0,
      ),
      cardTheme: CardThemeData(
        color: ConstTlColors.lightSurface1,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: ConstTlColors.lightBorder),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: ConstTlColors.lightSurface2,
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.lightBorder),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.lightBorder),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(10),
          borderSide: const BorderSide(color: ConstTlColors.lightTextMuted),
        ),
      ),
    );
  }
}
