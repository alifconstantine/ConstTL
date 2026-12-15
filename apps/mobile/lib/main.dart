import 'package:flutter/material.dart';
import 'package:flutter_svg/flutter_svg.dart';

import 'theme/consttl_theme.dart';

void main() {
  runApp(const ConstTlMobileApp());
}

class ByokProviderItem {
  const ByokProviderItem({
    required this.id,
    required this.name,
    required this.assetPath,
    required this.role,
    required this.defaultModel,
    required this.defaultEndpoint,
    this.monochrome = false,
  });

  final String id;
  final String name;
  final String assetPath;
  final String role;
  final String defaultModel;
  final String defaultEndpoint;
  final bool monochrome;
}

const List<ByokProviderItem> kByokProviders = [
  ByokProviderItem(
    id: 'gemini',
    name: 'Google Gemini',
    assetPath: 'assets/providers/gemini.svg',
    role: 'Realtime S2ST',
    defaultModel: 'gemini-4-live-translate',
    defaultEndpoint:
        'wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent',
  ),
  ByokProviderItem(
    id: 'openai',
    name: 'OpenAI',
    assetPath: 'assets/providers/openai.svg',
    role: 'Realtime S2ST',
    defaultModel: 'gpt-realtime',
    defaultEndpoint: 'wss://api.openai.com/v1/realtime',
    monochrome: true,
  ),
  ByokProviderItem(
    id: 'grok',
    name: 'xAI Grok',
    assetPath: 'assets/providers/grok.svg',
    role: 'Realtime S2ST',
    defaultModel: 'grok-3-fast',
    defaultEndpoint: 'wss://api.x.ai/v1/realtime',
    monochrome: true,
  ),
  ByokProviderItem(
    id: 'deepgram',
    name: 'Deepgram',
    assetPath: 'assets/providers/deepgram.svg',
    role: 'ASR & TTS',
    defaultModel: 'nova-3',
    defaultEndpoint: 'wss://api.deepgram.com/v1/listen',
  ),
  ByokProviderItem(
    id: 'openrouter',
    name: 'OpenRouter',
    assetPath: 'assets/providers/openrouter.svg',
    role: 'LLM Translate',
    defaultModel: 'google/gemini-2.5-flash',
    defaultEndpoint: 'https://openrouter.ai/api/v1',
    monochrome: true,
  ),
  ByokProviderItem(
    id: 'elevenlabs',
    name: 'ElevenLabs',
    assetPath: 'assets/providers/elevenlabs.svg',
    role: 'Voice TTS & ASR',
    defaultModel: 'eleven_flash_v2_5',
    defaultEndpoint: 'wss://api.elevenlabs.io/v1/text-to-speech',
    monochrome: true,
  ),
  ByokProviderItem(
    id: 'custom',
    name: 'Custom Provider',
    assetPath: 'assets/providers/custom.svg',
    role: 'Custom Endpoint',
    defaultModel: 'custom-model',
    defaultEndpoint: 'https://api.example.com/v1',
    monochrome: true,
  ),
];

const List<String> kLanguages = ['auto', 'id', 'en', 'ja', 'ko', 'zh', 'es', 'fr'];

class ConstTlMobileApp extends StatefulWidget {
  const ConstTlMobileApp({super.key});

  @override
  State<ConstTlMobileApp> createState() => _ConstTlMobileAppState();
}

class _ConstTlMobileAppState extends State<ConstTlMobileApp> {
  ThemeMode _themeMode = ThemeMode.dark;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'constTL',
      debugShowCheckedModeBanner: false,
      theme: ConstTlTheme.light(),
      darkTheme: ConstTlTheme.dark(),
      themeMode: _themeMode,
      home: ConstStudioMobileShell(
        isDark: _themeMode == ThemeMode.dark,
        onToggleTheme: () => setState(() {
          _themeMode =
              _themeMode == ThemeMode.dark ? ThemeMode.light : ThemeMode.dark;
        }),
      ),
    );
  }
}

/// Const Design System (Const Harness) aligned mobile shell.
/// Liquid Glass (`liquid_glass_easy`) stays deferred to the Mobile UI Polish phase.
class ConstStudioMobileShell extends StatefulWidget {
  const ConstStudioMobileShell({
    super.key,
    required this.isDark,
    required this.onToggleTheme,
  });

  final bool isDark;
  final VoidCallback onToggleTheme;

  @override
  State<ConstStudioMobileShell> createState() => _ConstStudioMobileShellState();
}

class _ConstStudioMobileShellState extends State<ConstStudioMobileShell> {
  int _tabIndex = 0;
  bool _faceToFace = false;
  String _providerId = 'gemini';
  String _sourceLang = 'auto';
  String _targetLang = 'id';
  String _langA = 'id';
  String _langB = 'en';
  bool _sideATurn = true;
  bool _muted = false;
  final Set<String> _configuredProviders = <String>{};

  ByokProviderItem get _activeProvider =>
      kByokProviders.firstWhere((p) => p.id == _providerId,
          orElse: () => kByokProviders.first);

  Color get _inkBright => widget.isDark
      ? ConstTlColors.darkTextBright
      : ConstTlColors.lightTextBright;

  Color get _inkPrimary => widget.isDark
      ? ConstTlColors.darkTextPrimary
      : ConstTlColors.lightTextPrimary;

  Color get _inkMuted => widget.isDark
      ? ConstTlColors.darkTextMuted
      : ConstTlColors.lightTextMuted;

  Color get _surface1 => widget.isDark
      ? ConstTlColors.darkSurface1
      : ConstTlColors.lightSurface1;

  Color get _surface2 => widget.isDark
      ? ConstTlColors.darkSurface2
      : ConstTlColors.lightSurface2;

  Color get _surface3 => widget.isDark
      ? ConstTlColors.darkSurface3
      : ConstTlColors.lightSurface3;

  Color get _border => widget.isDark
      ? ConstTlColors.darkBorder
      : ConstTlColors.lightBorder;

  Widget _buildBrandIcon(ByokProviderItem item, {double size = 18}) {
    return SvgPicture.asset(
      item.assetPath,
      width: size,
      height: size,
      colorFilter:
          item.monochrome ? ColorFilter.mode(_inkBright, BlendMode.srcIn) : null,
    );
  }

  Widget _buildChoiceChip({
    required String label,
    required bool selected,
    required VoidCallback onTap,
    Widget? leading,
  }) {
    return Material(
      color: selected ? _surface3 : _surface2,
      borderRadius: BorderRadius.circular(8),
      child: InkWell(
        borderRadius: BorderRadius.circular(8),
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (leading != null) ...[
                leading,
                const SizedBox(width: 6),
              ],
              Text(
                label,
                style: TextStyle(
                  fontSize: 12.5,
                  fontWeight: selected ? FontWeight.w500 : FontWeight.w400,
                  color: selected ? _inkBright : _inkPrimary,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final logoAsset = widget.isDark
        ? 'assets/brand/const-logo-dark-transparent.png'
        : 'assets/brand/const-logo-light-transparent.png';

    return Scaffold(
      appBar: AppBar(
        title: Row(
          children: [
            Image.asset(
              logoAsset,
              width: 22,
              height: 22,
              filterQuality: FilterQuality.medium,
            ),
            const SizedBox(width: 9),
            Text(
              'constTL',
              style: TextStyle(
                fontSize: 16,
                fontWeight: FontWeight.w600,
                letterSpacing: -0.3,
                color: _inkBright,
              ),
            ),
          ],
        ),
        actions: [
          IconButton(
            tooltip: _muted ? 'Unmute audio' : 'Mute audio',
            onPressed: () => setState(() => _muted = !_muted),
            icon: Icon(
              _muted ? Icons.volume_off_rounded : Icons.volume_up_rounded,
              size: 20,
              color: _muted ? ConstTlColors.liveRed : _inkPrimary,
            ),
          ),
          IconButton(
            tooltip: 'Switch appearance',
            onPressed: widget.onToggleTheme,
            icon: Icon(
              widget.isDark
                  ? Icons.light_mode_outlined
                  : Icons.dark_mode_outlined,
              size: 20,
              color: _inkPrimary,
            ),
          ),
        ],
      ),
      body: IndexedStack(
        index: _tabIndex,
        children: [
          _buildLiveTab(),
          _buildHistoryTab(),
          _buildProvidersTab(),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tabIndex,
        onDestinationSelected: (idx) => setState(() => _tabIndex = idx),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.mic_none_rounded),
            selectedIcon: Icon(Icons.mic_rounded),
            label: 'Live',
          ),
          NavigationDestination(
            icon: Icon(Icons.schedule_rounded),
            label: 'History',
          ),
          NavigationDestination(
            icon: Icon(Icons.tune_rounded),
            label: 'Providers',
          ),
        ],
      ),
    );
  }

  Widget _buildLiveTab() {
    final active = _activeProvider;
    final configured = _configuredProviders.contains(active.id);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 20),
      children: [
        // Mode switcher (Studio Monochrome pill track)
        Container(
          padding: const EdgeInsets.all(4),
          decoration: BoxDecoration(
            color: _surface1,
            borderRadius: BorderRadius.circular(12),
            border: Border.all(color: _border),
          ),
          child: Row(
            children: [
              Expanded(
                child: _buildModeSegment(
                  label: 'Live Mic',
                  icon: Icons.mic_none_rounded,
                  selected: !_faceToFace,
                  onTap: () => setState(() => _faceToFace = false),
                ),
              ),
              const SizedBox(width: 4),
              Expanded(
                child: _buildModeSegment(
                  label: 'Face-to-Face',
                  icon: Icons.swap_horiz_rounded,
                  selected: _faceToFace,
                  onTap: () => setState(() => _faceToFace = true),
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 14),

        // Provider strip
        Text(
          'Provider',
          style: TextStyle(
            fontSize: 12,
            fontWeight: FontWeight.w500,
            color: _inkMuted,
          ),
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: kByokProviders.map((p) {
            return _buildChoiceChip(
              label: p.name,
              selected: _providerId == p.id,
              leading: _buildBrandIcon(p, size: 15),
              onTap: () => setState(() => _providerId = p.id),
            );
          }).toList(),
        ),
        const SizedBox(height: 16),

        // Language controls
        if (_faceToFace) ...[
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: _surface1,
              borderRadius: BorderRadius.circular(16),
              border: Border.all(color: _border),
            ),
            child: Row(
              children: [
                Expanded(
                  child: _buildLangDropdown(
                    label: 'Speaker A',
                    value: _langA,
                    onChanged: (v) => setState(() => _langA = v),
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 10),
                  child: Material(
                    color: _surface2,
                    borderRadius: BorderRadius.circular(8),
                    child: InkWell(
                      borderRadius: BorderRadius.circular(8),
                      onTap: () => setState(() => _sideATurn = !_sideATurn),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 12,
                          vertical: 9,
                        ),
                        child: Text(
                          _sideATurn
                              ? '${_langA.toUpperCase()} to ${_langB.toUpperCase()}'
                              : '${_langB.toUpperCase()} to ${_langA.toUpperCase()}',
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.w500,
                            color: _inkBright,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
                Expanded(
                  child: _buildLangDropdown(
                    label: 'Speaker B',
                    value: _langB,
                    onChanged: (v) => setState(() => _langB = v),
                  ),
                ),
              ],
            ),
          ),
        ] else ...[
          Text(
            'Source',
            style: TextStyle(
              fontSize: 12,
              fontWeight: FontWeight.w500,
              color: _inkMuted,
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: kLanguages.map((code) {
              return _buildChoiceChip(
                label: code == 'auto' ? 'Auto' : code.toUpperCase(),
                selected: _sourceLang == code,
                onTap: () => setState(() => _sourceLang = code),
              );
            }).toList(),
          ),
          const SizedBox(height: 14),
          Text(
            'Target',
            style: TextStyle(
              fontSize: 12,
              fontWeight: FontWeight.w500,
              color: _inkMuted,
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: kLanguages.where((c) => c != 'auto').map((code) {
              return _buildChoiceChip(
                label: code.toUpperCase(),
                selected: _targetLang == code,
                onTap: () => setState(() => _targetLang = code),
              );
            }).toList(),
          ),
        ],
        const SizedBox(height: 16),

        // Source surface (Zero internal divider lines — tonal separation)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  _faceToFace
                      ? (_sideATurn ? 'Speaker A' : 'Speaker B')
                      : 'Original',
                  style: TextStyle(
                    fontSize: 11.5,
                    fontWeight: FontWeight.w500,
                    color: _inkMuted,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  configured
                      ? 'Ready to capture microphone audio with ${active.name}.'
                      : 'Configure your ${active.name} API key in Providers to start live interpreting.',
                  style: TextStyle(
                    color: _inkPrimary,
                    fontSize: 14.5,
                    height: 1.5,
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 10),

        // Translation surface (Crisp #ffffff reading ink)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(18),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Translation (${(_faceToFace ? (_sideATurn ? _langB : _langA) : _targetLang).toUpperCase()})',
                  style: TextStyle(
                    fontSize: 11.5,
                    fontWeight: FontWeight.w500,
                    color: _inkPrimary,
                  ),
                ),
                const SizedBox(height: 10),
                Text(
                  'Live translated captions and speech output will appear here.',
                  style: TextStyle(
                    fontSize: 19,
                    fontWeight: FontWeight.w500,
                    height: 1.45,
                    color: _inkBright,
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 16),

        // High-contrast monochrome Const primary CTA
        SizedBox(
          width: double.infinity,
          height: 46,
          child: FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: _inkBright,
              foregroundColor: widget.isDark
                  ? ConstTlColors.darkCanvas
                  : Colors.white,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(10),
              ),
            ),
            onPressed: configured ? null : () => setState(() => _tabIndex = 2),
            child: Text(
              configured
                  ? 'Start Microphone'
                  : 'Configure ${active.name} Key',
              style: const TextStyle(fontWeight: FontWeight.w500, fontSize: 14),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildModeSegment({
    required String label,
    required IconData icon,
    required bool selected,
    required VoidCallback onTap,
  }) {
    return Material(
      color: selected ? _surface3 : Colors.transparent,
      borderRadius: BorderRadius.circular(8),
      child: InkWell(
        borderRadius: BorderRadius.circular(8),
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 9),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                icon,
                size: 16,
                color: selected ? _inkBright : _inkMuted,
              ),
              const SizedBox(width: 6),
              Text(
                label,
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: selected ? FontWeight.w500 : FontWeight.w400,
                  color: selected ? _inkBright : _inkMuted,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildLangDropdown({
    required String label,
    required String value,
    required ValueChanged<String> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: TextStyle(fontSize: 11.5, color: _inkMuted),
        ),
        DropdownButton<String>(
          isExpanded: true,
          underline: const SizedBox.shrink(),
          value: value,
          dropdownColor: _surface1,
          items: kLanguages
              .where((c) => c != 'auto')
              .map(
                (c) => DropdownMenuItem(
                  value: c,
                  child: Text(
                    c.toUpperCase(),
                    style: TextStyle(color: _inkBright, fontSize: 13.5),
                  ),
                ),
              )
              .toList(),
          onChanged: (v) {
            if (v != null) onChanged(v);
          },
        ),
      ],
    );
  }

  Widget _buildHistoryTab() {
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        children: [
          const TextField(
            decoration: InputDecoration(
              prefixIcon: Icon(Icons.search_rounded, size: 18),
              hintText: 'Search saved captions…',
            ),
          ),
          Expanded(
            child: Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 300),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Container(
                      width: 48,
                      height: 48,
                      decoration: BoxDecoration(
                        color: _surface2,
                        borderRadius: BorderRadius.circular(16),
                        border: Border.all(color: _border),
                      ),
                      child: Icon(
                        Icons.schedule_rounded,
                        size: 22,
                        color: _inkPrimary,
                      ),
                    ),
                    const SizedBox(height: 14),
                    Text(
                      'No saved sessions',
                      style: TextStyle(
                        fontSize: 15,
                        fontWeight: FontWeight.w500,
                        color: _inkBright,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Completed sessions are archived to SQLite with audio replay and SRT, VTT, or TXT export.',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 13,
                        height: 1.5,
                        color: _inkMuted,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildProvidersTab() {
    return ListView.separated(
      padding: const EdgeInsets.all(16),
      itemCount: kByokProviders.length,
      separatorBuilder: (_, __) => const SizedBox(height: 10),
      itemBuilder: (context, index) {
        final item = kByokProviders[index];
        final isReady = _configuredProviders.contains(item.id);
        return Card(
          child: ListTile(
            contentPadding:
                const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
            leading: Container(
              width: 38,
              height: 38,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: _surface2,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: _border),
              ),
              child: _buildBrandIcon(item, size: 18),
            ),
            title: Text(
              item.name,
              style: TextStyle(
                fontWeight: FontWeight.w500,
                fontSize: 14,
                color: _inkBright,
              ),
            ),
            subtitle: Text(
              '${item.role} · ${item.defaultModel}',
              style: TextStyle(color: _inkMuted, fontSize: 12),
            ),
            trailing: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 7,
                  height: 7,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: isReady
                        ? ConstTlColors.readyGreen
                        : _inkMuted.withValues(alpha: 0.4),
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  isReady ? 'Saved' : 'Set key',
                  style: TextStyle(
                    color: isReady ? ConstTlColors.readyGreen : _inkMuted,
                    fontWeight: FontWeight.w500,
                    fontSize: 12,
                  ),
                ),
              ],
            ),
            onTap: () => _openProviderSheet(item),
          ),
        );
      },
    );
  }

  void _openProviderSheet(ByokProviderItem item) {
    final keyController = TextEditingController();
    final endpointController =
        TextEditingController(text: item.defaultEndpoint);
    final modelController = TextEditingController(text: item.defaultModel);

    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: _surface1,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(20)),
      ),
      builder: (ctx) {
        return Padding(
          padding: EdgeInsets.fromLTRB(
            18,
            20,
            18,
            MediaQuery.of(ctx).viewInsets.bottom + 24,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  _buildBrandIcon(item, size: 22),
                  const SizedBox(width: 10),
                  Text(
                    item.name,
                    style: TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.w600,
                      color: _inkBright,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 16),
              TextField(
                controller: keyController,
                obscureText: true,
                decoration: const InputDecoration(
                  labelText: 'API Key (OS Keychain / Keystore)',
                ),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: modelController,
                decoration: const InputDecoration(
                  labelText: 'Model',
                ),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: endpointController,
                decoration: const InputDecoration(
                  labelText: 'Endpoint URL',
                ),
              ),
              const SizedBox(height: 18),
              SizedBox(
                width: double.infinity,
                height: 44,
                child: FilledButton(
                  style: FilledButton.styleFrom(
                    backgroundColor: _inkBright,
                    foregroundColor: widget.isDark
                        ? ConstTlColors.darkCanvas
                        : Colors.white,
                    shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(10),
                    ),
                  ),
                  onPressed: () {
                    if (keyController.text.trim().isNotEmpty) {
                      setState(() => _configuredProviders.add(item.id));
                    }
                    Navigator.of(ctx).pop();
                  },
                  child: const Text(
                    'Save Provider',
                    style: TextStyle(fontWeight: FontWeight.w500),
                  ),
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
