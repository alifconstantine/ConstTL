import 'package:flutter/material.dart';

/// constTL visual tokens synced with DESIGN.md:
/// - Dark Mode Canvas: #070708
/// - Light Mode Canvas: #FFFFFF
/// - Primary Accent Blue: #2F71E3
class ConstTlColors {
  ConstTlColors._();

  static const Color accentPrimary = Color(0xFF2F71E3);
  static const Color accentHover = Color(0xFF245EC7);
  static const Color accentBright = Color(0xFF528BFF);

  // Dark Mode
  static const Color darkCanvas = Color(0xFF070708);
  static const Color darkSurface1 = Color(0xFF0E1014);
  static const Color darkSurface2 = Color(0xFF161922);
  static const Color darkBorder = Color(0xFF1E222D);
  static const Color darkTextPrimary = Color(0xFFF5F7FA);
  static const Color darkTextSecondary = Color(0xFF9BA3B4);

  // Light Mode
  static const Color lightCanvas = Color(0xFFFFFFFF);
  static const Color lightSurface1 = Color(0xFFF6F8FB);
  static const Color lightSurface2 = Color(0xFFEDF1F7);
  static const Color lightBorder = Color(0xFFE6EAF0);
  static const Color lightTextPrimary = Color(0xFF0B0D12);
  static const Color lightTextSecondary = Color(0xFF4E586B);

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
        primary: ConstTlColors.accentPrimary,
        secondary: ConstTlColors.accentBright,
        surface: ConstTlColors.darkSurface1,
        onPrimary: Colors.white,
        onSurface: ConstTlColors.darkTextPrimary,
        outline: ConstTlColors.darkBorder,
      ),
      cardTheme: CardThemeData(
        color: ConstTlColors.darkSurface1,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(20),
          side: const BorderSide(color: ConstTlColors.darkBorder),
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
        primary: ConstTlColors.accentPrimary,
        secondary: ConstTlColors.accentPrimary,
        surface: ConstTlColors.lightSurface1,
        onPrimary: Colors.white,
        onSurface: ConstTlColors.lightTextPrimary,
        outline: ConstTlColors.lightBorder,
      ),
      cardTheme: CardThemeData(
        color: ConstTlColors.lightSurface1,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(20),
          side: const BorderSide(color: ConstTlColors.lightBorder),
        ),
      ),
    );
  }
}
