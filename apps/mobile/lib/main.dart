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
      home: LunaParityMobileShell(
        isDark: _themeMode == ThemeMode.dark,
        onToggleTheme: () => setState(() {
          _themeMode =
              _themeMode == ThemeMode.dark ? ThemeMode.light : ThemeMode.dark;
        }),
      ),
    );
  }
}

/// Luna Translator parity mobile layout (Liquid Glass deferred to UI Polish phase).
class LunaParityMobileShell extends StatefulWidget {
  const LunaParityMobileShell({
    super.key,
    required this.isDark,
    required this.onToggleTheme,
  });

  final bool isDark;
  final VoidCallback onToggleTheme;

  @override
  State<LunaParityMobileShell> createState() => _LunaParityMobileShellState();
}

class _LunaParityMobileShellState extends State<LunaParityMobileShell> {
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

  Widget _buildBrandIcon(ByokProviderItem item, {double size = 18}) {
    final tint = widget.isDark
        ? ConstTlColors.darkTextPrimary
        : ConstTlColors.lightTextPrimary;
    return SvgPicture.asset(
      item.assetPath,
      width: size,
      height: size,
      colorFilter:
          item.monochrome ? ColorFilter.mode(tint, BlendMode.srcIn) : null,
    );
  }

  @override
  Widget build(BuildContext context) {
    final secondaryText = widget.isDark
        ? ConstTlColors.darkTextSecondary
        : ConstTlColors.lightTextSecondary;

    return Scaffold(
      appBar: AppBar(
        backgroundColor: widget.isDark
            ? ConstTlColors.darkSurface1
            : ConstTlColors.lightSurface1,
        elevation: 0,
        title: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text(
              'constTL',
              style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
            ),
            Text(
              'Local-First · Simultaneous Interpreting',
              style: TextStyle(
                fontSize: 11,
                color: ConstTlColors.accentPrimary,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => setState(() => _muted = !_muted),
            child: Text(_muted ? 'Unmute' : 'Mute'),
          ),
          IconButton(
            tooltip: 'Toggle Dark / Light Mode',
            onPressed: widget.onToggleTheme,
            icon: Icon(
              widget.isDark
                  ? Icons.light_mode_rounded
                  : Icons.dark_mode_rounded,
            ),
          ),
        ],
      ),
      body: IndexedStack(
        index: _tabIndex,
        children: [
          _buildLiveTab(secondaryText),
          _buildHistoryTab(secondaryText),
          _buildProvidersTab(secondaryText),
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
            icon: Icon(Icons.history_rounded),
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

  Widget _buildLiveTab(Color secondaryText) {
    final active = _activeProvider;
    final configured = _configuredProviders.contains(active.id);

    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        const Text('Mode', style: TextStyle(fontWeight: FontWeight.w600)),
        const SizedBox(height: 6),
        SegmentedButton<bool>(
          segments: const [
            ButtonSegment<bool>(
              value: false,
              icon: Icon(Icons.mic_rounded),
              label: Text('Solo Mic'),
            ),
            ButtonSegment<bool>(
              value: true,
              icon: Icon(Icons.swap_horiz_rounded),
              label: Text('Face-to-Face'),
            ),
          ],
          selected: <bool>{_faceToFace},
          onSelectionChanged: (s) => setState(() => _faceToFace = s.first),
        ),
        const SizedBox(height: 14),
        const Text('Provider', style: TextStyle(fontWeight: FontWeight.w600)),
        const SizedBox(height: 8),
        Wrap(
          spacing: 8,
          runSpacing: 6,
          children: kByokProviders.map((p) {
            return FilterChip(
              avatar: _buildBrandIcon(p, size: 16),
              label: Text(p.name),
              selected: _providerId == p.id,
              onSelected: (_) => setState(() => _providerId = p.id),
            );
          }).toList(),
        ),
        const SizedBox(height: 14),
        if (_faceToFace) ...[
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text('Speaker A',
                        style: TextStyle(fontWeight: FontWeight.w600)),
                    DropdownButton<String>(
                      isExpanded: true,
                      value: _langA,
                      items: kLanguages
                          .where((c) => c != 'auto')
                          .map((c) => DropdownMenuItem(
                                value: c,
                                child: Text(c.toUpperCase()),
                              ))
                          .toList(),
                      onChanged: (v) {
                        if (v != null) setState(() => _langA = v);
                      },
                    ),
                  ],
                ),
              ),
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 8),
                child: OutlinedButton(
                  onPressed: () => setState(() => _sideATurn = !_sideATurn),
                  child: Text(
                    _sideATurn
                        ? '${_langA.toUpperCase()} → ${_langB.toUpperCase()}'
                        : '${_langB.toUpperCase()} → ${_langA.toUpperCase()}',
                  ),
                ),
              ),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text('Speaker B',
                        style: TextStyle(fontWeight: FontWeight.w600)),
                    DropdownButton<String>(
                      isExpanded: true,
                      value: _langB,
                      items: kLanguages
                          .where((c) => c != 'auto')
                          .map((c) => DropdownMenuItem(
                                value: c,
                                child: Text(c.toUpperCase()),
                              ))
                          .toList(),
                      onChanged: (v) {
                        if (v != null) setState(() => _langB = v);
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
        ] else ...[
          const Text('Source Language',
              style: TextStyle(fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            children: kLanguages.map((code) {
              return FilterChip(
                label: Text(code == 'auto' ? 'Auto' : code.toUpperCase()),
                selected: _sourceLang == code,
                onSelected: (_) => setState(() => _sourceLang = code),
              );
            }).toList(),
          ),
          const SizedBox(height: 14),
          const Text('Target Language',
              style: TextStyle(fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            children: kLanguages.where((c) => c != 'auto').map((code) {
              return FilterChip(
                label: Text(code.toUpperCase()),
                selected: _targetLang == code,
                onSelected: (_) => setState(() => _targetLang = code),
              );
            }).toList(),
          ),
        ],
        const SizedBox(height: 16),
        // Luna-style two-part caption card (ORIGINAL / Divider / TRANSLATION)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'ORIGINAL',
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w700,
                    color: secondaryText,
                    letterSpacing: 0.8,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  configured
                      ? 'Ready to capture microphone audio with ${active.name}.'
                      : 'Configure your ${active.name} API key in the Providers tab to start live interpreting.',
                  style: TextStyle(color: secondaryText, fontSize: 14),
                ),
                const Padding(
                  padding: EdgeInsets.symmetric(vertical: 14),
                  child: Divider(height: 1),
                ),
                Text(
                  'TRANSLATION (${_targetLang.toUpperCase()})',
                  style: const TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w700,
                    color: ConstTlColors.accentPrimary,
                    letterSpacing: 0.8,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  'Translated captions and real-time speech output will appear here.',
                  style: TextStyle(
                    fontSize: 17,
                    fontWeight: FontWeight.w500,
                    color: secondaryText,
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 14),
        SizedBox(
          width: double.infinity,
          child: FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: ConstTlColors.accentPrimary,
              foregroundColor: Colors.white,
              padding: const EdgeInsets.symmetric(vertical: 14),
            ),
            onPressed: configured
                ? null
                : () => setState(() => _tabIndex = 2),
            child: Text(
              configured
                  ? 'Start Microphone (Native Audio + FRB lands in Sub-Slice 1C)'
                  : 'Configure ${active.name} API Key',
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildHistoryTab(Color secondaryText) {
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        children: [
          const TextField(
            decoration: InputDecoration(
              prefixIcon: Icon(Icons.search_rounded),
              hintText: 'Search saved transcripts (SQLite FTS5)…',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 24),
          Text(
            'No saved sessions yet.\nCompleted sessions will be searchable and exportable to .SRT / .VTT / .TXT.',
            textAlign: TextAlign.center,
            style: TextStyle(color: secondaryText),
          ),
        ],
      ),
    );
  }

  Widget _buildProvidersTab(Color secondaryText) {
    return ListView.separated(
      padding: const EdgeInsets.all(16),
      itemCount: kByokProviders.length,
      separatorBuilder: (_, __) => const SizedBox(height: 10),
      itemBuilder: (context, index) {
        final item = kByokProviders[index];
        final isReady = _configuredProviders.contains(item.id);
        return Card(
          child: ListTile(
            leading: Container(
              width: 38,
              height: 38,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: widget.isDark
                    ? ConstTlColors.darkCanvas
                    : ConstTlColors.lightCanvas,
                borderRadius: BorderRadius.circular(10),
              ),
              child: _buildBrandIcon(item, size: 20),
            ),
            title: Text(item.name,
                style: const TextStyle(fontWeight: FontWeight.w600)),
            subtitle: Text('${item.role} · ${item.defaultModel}',
                style: TextStyle(color: secondaryText, fontSize: 12)),
            trailing: Text(
              isReady ? 'Saved' : 'Set Key',
              style: TextStyle(
                color: isReady
                    ? ConstTlColors.readyGreen
                    : ConstTlColors.accentPrimary,
                fontWeight: FontWeight.w600,
                fontSize: 12,
              ),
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
      builder: (ctx) {
        return Padding(
          padding: EdgeInsets.fromLTRB(
            16,
            20,
            16,
            MediaQuery.of(ctx).viewInsets.bottom + 20,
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
                    style: const TextStyle(
                        fontSize: 17, fontWeight: FontWeight.w700),
                  ),
                ],
              ),
              const SizedBox(height: 14),
              TextField(
                controller: keyController,
                obscureText: true,
                decoration: const InputDecoration(
                  labelText: 'API Key (OS Keychain / Keystore)',
                  border: OutlineInputBorder(),
                ),
              ),
              const SizedBox(height: 10),
              TextField(
                controller: modelController,
                decoration: const InputDecoration(
                  labelText: 'Model',
                  border: OutlineInputBorder(),
                ),
              ),
              const SizedBox(height: 10),
              TextField(
                controller: endpointController,
                decoration: const InputDecoration(
                  labelText: 'Endpoint URL',
                  border: OutlineInputBorder(),
                ),
              ),
              const SizedBox(height: 14),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  style: FilledButton.styleFrom(
                    backgroundColor: ConstTlColors.accentPrimary,
                    foregroundColor: Colors.white,
                  ),
                  onPressed: () {
                    if (keyController.text.trim().isNotEmpty) {
                      setState(() => _configuredProviders.add(item.id));
                    }
                    Navigator.of(ctx).pop();
                  },
                  child: const Text('Save Provider'),
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
