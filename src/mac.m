// CIO' CHE SLINT NON DA' SUL MAC: gli avvisi, l'icona nella barra dei menu, i menu, la chiusura, i pannelli dei file, i filmati.
// Funzioni in C, chiamate da `sistema_mac.rs` e `filmato_mac.rs`; di THE CHAT qui c'e' solo il nome e il disegno dell'icona.
// Dove non e' detto altro si chiamano dal filo dell'interfaccia.
#import <AVFoundation/AVFoundation.h>
#import <Accelerate/Accelerate.h>
#import <AppKit/AppKit.h>
#import <AudioToolbox/AudioToolbox.h>
#import <QuartzCore/QuartzCore.h>
#import <UserNotifications/UserNotifications.h>
#import <objc/runtime.h>
#import <sys/xattr.h>

static NSString *const NOME = @"THE CHAT";
// cosa: 1 la finestra e' davanti, o non lo e' piu'; 2 il clic su un avviso (a, b); 3 si esce; 4 una voce di «Modifica» (a: la lettera,
// b: 1 col Maiuscolo, 2 se Cmd e' gia' premuto); 5 la finestra deve tornare
typedef void (*Racconta)(int cosa, int64_t a, int64_t b);
static Racconta racconta;
static NSWindow *finestra;
static NSStatusItem *icona;
static id sveglio;
static BOOL bloccato, prova;

static NSString *testo(const char *t) { return (t ? [NSString stringWithUTF8String:t] : nil) ?: @""; }

// ---- gli avvisi

@interface Avvisi : NSObject <UNUserNotificationCenterDelegate>
@end
@implementation Avvisi
// il motore ha gia' controllato che la chat non sia quella davanti
- (void)userNotificationCenter:(UNUserNotificationCenter *)c willPresentNotification:(UNNotification *)n withCompletionHandler:(void (^)(UNNotificationPresentationOptions))fai {
    fai(UNNotificationPresentationOptionBanner | UNNotificationPresentationOptionSound);
}
- (void)userNotificationCenter:(UNUserNotificationCenter *)c didReceiveNotificationResponse:(UNNotificationResponse *)r withCompletionHandler:(void (^)(void))fatto {
    NSDictionary *i = r.notification.request.content.userInfo;
    int64_t a = [i[@"a"] longLongValue], b = [i[@"b"] longLongValue];
    dispatch_async(dispatch_get_main_queue(), ^{ racconta(5, 0, 0); if (a) racconta(2, a, b); fatto(); });
}
@end

static Avvisi *avvisi;
/// Fuori da un pacchetto .app il centro notifiche non c'e', e chiederlo fa cadere il programma.
static UNUserNotificationCenter *centro(void) {
    if (prova || ![NSBundle.mainBundle.bundleURL.pathExtension isEqual:@"app"]) return nil;
    return UNUserNotificationCenter.currentNotificationCenter;
}
static NSString *voce(int64_t a, int64_t b) { return [NSString stringWithFormat:@"%lld:%lld", a, b]; }

/// Uno per chat: quello nuovo prende il posto di quello di prima. Il permesso si chiede al primo.
void mac_avviso(const char *titolo, const char *corpo, bool suono, int64_t a, int64_t b) {
    @autoreleasepool {
        UNMutableNotificationContent *c = [UNMutableNotificationContent new];
        c.title = testo(titolo);
        c.body = testo(corpo);
        c.sound = suono ? UNNotificationSound.defaultSound : nil;
        c.userInfo = @{@"a": @(a), @"b": @(b)};
        UNNotificationRequest *r = [UNNotificationRequest requestWithIdentifier:voce(a, b) content:c trigger:nil];
        UNUserNotificationCenter *q = centro();
        [q requestAuthorizationWithOptions:UNAuthorizationOptionAlert | UNAuthorizationOptionSound completionHandler:^(BOOL si, NSError *e) { if (si) [q addNotificationRequest:r withCompletionHandler:nil]; }];
    }
}
void mac_togli_avviso(int64_t a, int64_t b) { [centro() removeDeliveredNotificationsWithIdentifiers:@[voce(a, b), voce(a, 0)]]; }
void mac_togli_avvisi(void) { [centro() removeAllDeliveredNotifications]; }

// ---- la finestra

/// In primo piano e in vista: non basta che l'app sia attiva, lo schermo puo' essere spento o bloccato.
bool mac_davanti(void) {
    return !prova && NSApp.isActive && !bloccato && finestra.isVisible && !finestra.isMiniaturized && (finestra.occlusionState & NSWindowOcclusionStateVisible);
}

/// I testi dei menu, nella lingua dell'app: li da' `sistema_mac.rs`, in quest'ordine.
enum { APRI, ESCI, NASCONDI, MODIFICA, ANNULLA, RIPRISTINA, TAGLIA, COPIA, INCOLLA, TUTTO, FINESTRA, CONTRAI, CHIUDI, QUANTI };
static NSArray<NSString *> *detti;

static void togli_icona(void) { if (icona) { [NSStatusBar.systemStatusBar removeStatusItem:icona]; icona = nil; } }

void mac_mostra(void) {
    if (prova) return;
    togli_icona();
    NSApp.activationPolicy = NSApplicationActivationPolicyRegular;
    if (finestra.isMiniaturized) [finestra deminiaturize:nil];
    [finestra makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
}

/// Le due nuvolette dell'app (`IconaNuvolette`): al doppio, nitide sul Retina.
static NSImage *nuvolette(CGFloat misura) {
    NSString *(^n)(NSString *, NSString *, double) = ^(NSString *d, NSString *c, double b) { return [NSString stringWithFormat:@"<path d=\"%@\" fill=\"%@\" stroke=\"%@\" stroke-width=\"%g\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", d, c, c, b]; };
    NSString *davanti = @"M1 26.6l1.5-5.1a9 9 0 1 1 3.6 3.6z", *t = [NSString stringWithFormat:@"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"%g\" height=\"%g\" viewBox=\"0 0 27.4 27.4\">%@%@%@%@</svg>", misura * 2, misura * 2,
        n(@"M26.4 19.4l-1.5-5.1a9 9 0 1 0-3.6 3.6z", @"#ff1f1f", 1), n(davanti, @"#000000", 3.6), n(davanti, @"#ffffff", 1),
        @"<g fill=\"#ff1f1f\"><circle cx=\"6.2\" cy=\"17.2\" r=\"1.5\"/><circle cx=\"10.4\" cy=\"17.2\" r=\"1.5\"/><circle cx=\"14.6\" cy=\"17.2\" r=\"1.5\"/></g>"];
    NSImage *i = [[NSImage alloc] initWithData:[t dataUsingEncoding:NSUTF8StringEncoding]];
    i.size = NSMakeSize(misura, misura);
    return i;
}

@interface Voci : NSObject
@end
@implementation Voci
- (void)apri:(id)x { racconta(5, 0, 0); }
@end
static Voci *voci;

static void menu_icona(void) {
    NSMenu *m = [NSMenu new];
    [m addItemWithTitle:detti[APRI] action:@selector(apri:) keyEquivalent:@""].target = voci;
    [m addItem:NSMenuItem.separatorItem];
    [m addItemWithTitle:detti[ESCI] action:@selector(terminate:) keyEquivalent:@""];
    icona.menu = m;
}

/// Resta solo l'icona nella barra dei menu.
void mac_nascondi(void) {
    if (prova) return;
    NSApp.activationPolicy = NSApplicationActivationPolicyAccessory;
    if (icona) return;
    icona = [NSStatusBar.systemStatusBar statusItemWithLength:NSSquareStatusItemLength];
    icona.button.image = nuvolette(18);
    icona.button.toolTip = NOME;
    menu_icona();
}

// ---- cio' che si aggiunge al delegato dell'app, che e' di winit

static void lettera(char c, BOOL maiuscolo) { racconta(4, c, (maiuscolo ? 1 : 0) | (NSEvent.modifierFlags & NSEventModifierFlagCommand ? 2 : 0)); }
// i campi di un pannello rispondono da se'; se nessuno risponde, tocca alla finestra
static void taglia(id s, SEL c, id x) { lettera('x', NO); }
static void copia(id s, SEL c, id x) { lettera('c', NO); }
static void incolla(id s, SEL c, id x) { lettera('v', NO); }
static void tutto(id s, SEL c, id x) { lettera('a', NO); }
static void annulla(id s, SEL c, id x) { lettera('z', NO); }
static void rifai(id s, SEL c, id x) { lettera('z', YES); }
/// Cmd+Q, «Esci», la fine della sessione: chi ascolta fa le ultime cose e poi termina il processo.
static NSUInteger esce(id s, SEL c, id app) { togli_icona(); racconta(3, 0, 0); return NSTerminateLater; }
static BOOL riapri(id s, SEL c, id app, BOOL viste) { racconta(5, 0, 0); return NO; }

static void barra(void) {
    NSMenu *b = [NSMenu new];
    void (^menu)(NSString *, NSArray *) = ^(NSString *titolo, NSArray *righe) {
        NSMenuItem *v = [NSMenuItem new];
        NSMenu *m = [[NSMenu alloc] initWithTitle:titolo];
        for (NSArray *r in righe) { if (r.count) [m addItemWithTitle:r[0] action:NSSelectorFromString(r[1]) keyEquivalent:r[2]].tag = 1; else [m addItem:NSMenuItem.separatorItem]; }
        v.submenu = m;
        [b addItem:v];
    };
    menu(NOME, @[@[detti[NASCONDI], @"hide:", @"h"], @[], @[detti[ESCI], @"terminate:", @"q"]]);
    menu(detti[MODIFICA], @[@[detti[ANNULLA], @"annullaScritto:", @"z"], @[detti[RIPRISTINA], @"rifaiScritto:", @"Z"], @[], @[detti[TAGLIA], @"cut:", @"x"], @[detti[COPIA], @"copy:", @"c"], @[detti[INCOLLA], @"paste:", @"v"], @[detti[TUTTO], @"selectAll:", @"a"]]);
    menu(detti[FINESTRA], @[@[detti[CONTRAI], @"performMiniaturize:", @"m"], @[detti[CHIUDI], @"performClose:", @"w"]]);
    NSApp.mainMenu = b;
}

/// I menu nella lingua scelta: all'avvio, prima di `mac_parti`, e a ogni cambio.
void mac_menu(const char *const *t) {
    NSMutableArray *v = [NSMutableArray new];
    for (int i = 0; i < QUANTI; i++) [v addObject:testo(t[i])];
    detti = v;
    if (!finestra) return;
    barra();
    if (icona) menu_icona();
}
/// Le voci della barra dei menu, per le prove; non quelle che macOS aggiunge da se' (dettatura, emoji), nella lingua del Mac. Va liberato.
char *mac_voci(void) {
    @autoreleasepool {
        NSMutableArray *v = [NSMutableArray new];
        for (NSMenuItem *m in NSApp.mainMenu.itemArray) { [v addObject:m.submenu.title]; for (NSMenuItem *x in m.submenu.itemArray) if (x.tag == 1) [v addObject:x.title]; }
        return strdup([v componentsJoinedByString:@"|"].UTF8String);
    }
}

/// Una volta, col giro degli eventi gia' partito. `vista` e' la NSView della finestra.
void mac_parti(Racconta r, void *vista, bool in_prova) {
    racconta = r;
    prova = in_prova;
    finestra = ((__bridge NSView *)vista).window;
    voci = [Voci new];
    finestra.appearance = [NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
    finestra.tabbingMode = NSWindowTabbingModeDisallowed;
    Class d = [NSApp.delegate class];
    struct { const char *nome; IMP fa; const char *tipi; } nuovi[] = {
        {"cut:", (IMP)taglia, "v@:@"}, {"copy:", (IMP)copia, "v@:@"}, {"paste:", (IMP)incolla, "v@:@"}, {"selectAll:", (IMP)tutto, "v@:@"}, {"annullaScritto:", (IMP)annulla, "v@:@"}, {"rifaiScritto:", (IMP)rifai, "v@:@"},
        {"applicationShouldTerminate:", (IMP)esce, "Q@:@"}, {"applicationShouldHandleReopen:hasVisibleWindows:", (IMP)riapri, "B@:@B"}};
    for (size_t i = 0; i < sizeof nuovi / sizeof *nuovi; i++) class_addMethod(d, sel_registerName(nuovi[i].nome), nuovi[i].fa, nuovi[i].tipi);
    barra();
    if (prova) return;
    avvisi = [Avvisi new];
    centro().delegate = avvisi;
    // da coperta o nascosta macOS rallenterebbe l'app, e gli avvisi tarderebbero. Il Mac puo' comunque dormire
    sveglio = [NSProcessInfo.processInfo beginActivityWithOptions:NSActivityUserInitiatedAllowingIdleSystemSleep reason:@"messaggi in arrivo"];
    void (^guarda)(NSNotification *) = ^(NSNotification *n) { racconta(1, 0, 0); };
    for (NSNotificationName n in @[NSApplicationDidBecomeActiveNotification, NSApplicationDidResignActiveNotification, NSWindowDidChangeOcclusionStateNotification, NSWindowDidMiniaturizeNotification, NSWindowDidDeminiaturizeNotification])
        [NSNotificationCenter.defaultCenter addObserverForName:n object:nil queue:NSOperationQueue.mainQueue usingBlock:guarda];
    for (NSString *n in @[@"com.apple.screenIsLocked", @"com.apple.screenIsUnlocked"])
        [NSDistributedNotificationCenter.defaultCenter addObserverForName:n object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *x) { bloccato = [x.name hasSuffix:@"Locked"]; racconta(1, 0, 0); }];
    racconta(1, 0, 0);
}

/// Il processo finisce qui, da qualunque filo, senza smontare niente.
void mac_fine(void) { _exit(0); }

// ---- i file

/// Dove salvare (`nome`), o quale file prendere (NULL). Si chiama da un altro filo, e aspetta la persona. Il testo va liberato.
char *mac_scegli(const char *nome) {
    NSString *n = nome ? testo(nome) : nil;
    __block char *scelto = NULL;
    dispatch_semaphore_t s = dispatch_semaphore_create(0);
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!finestra.isVisible) { dispatch_semaphore_signal(s); return; }
        NSSavePanel *p;
        if (n) { p = [NSSavePanel savePanel]; p.nameFieldStringValue = n; p.extensionHidden = NO; }
        else { NSOpenPanel *o = [NSOpenPanel openPanel]; o.canChooseDirectories = NO; o.allowsMultipleSelection = NO; p = o; }
        [p beginSheetModalForWindow:finestra completionHandler:^(NSModalResponse r) {
            if (r == NSModalResponseOK && p.URL.path) scelto = strdup(p.URL.path.UTF8String);
            dispatch_semaphore_signal(s);
        }];
    });
    dispatch_semaphore_wait(s, DISPATCH_TIME_FOREVER);
    return scelto;
}

/// Il segno di cio' che arriva da fuori: macOS lo controlla prima di aprirlo. Da qualunque filo.
void mac_da_internet(const char *p) {
    @autoreleasepool {
        [[NSURL fileURLWithPath:testo(p)] setResourceValue:@{(__bridge NSString *)kLSQuarantineTypeKey: (__bridge NSString *)kLSQuarantineTypeInstantMessageAttachment, (__bridge NSString *)kLSQuarantineAgentNameKey: NOME} forKey:NSURLQuarantinePropertiesKey error:nil];
    }
}
/// Se nessun programma lo sa aprire, lo si mostra nella sua cartella.
void mac_apri(const char *p) { @autoreleasepool { NSURL *f = [NSURL fileURLWithPath:testo(p)]; if (![NSWorkspace.sharedWorkspace openURL:f]) [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[f]]; } }
void mac_mostra_file(const char *p) { @autoreleasepool { [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[[NSURL fileURLWithPath:testo(p)]]]; } }
void mac_sito(const char *u) { @autoreleasepool { NSURL *i = [NSURL URLWithString:testo(u)]; if (i) [NSWorkspace.sharedWorkspace openURL:i]; } }

// ---- le prove

/// Un tasto come lo manda macOS: `codice` della tastiera, il testo che darebbe, 1 Cmd, 2 Maiuscolo.
void mac_tasto(int codice, const char *t, int con) {
    NSEventModifierFlags m = (con & 1 ? NSEventModifierFlagCommand : 0) | (con & 2 ? NSEventModifierFlagShift : 0);
    for (int su = 0; su < 2; su++) {
        NSEvent *e = [NSEvent keyEventWithType:su ? NSEventTypeKeyUp : NSEventTypeKeyDown location:NSZeroPoint modifierFlags:m timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:finestra.windowNumber context:nil characters:testo(t) charactersIgnoringModifiers:testo(t) isARepeat:NO keyCode:codice];
        // un'app non attiva non guarda i suoi menu, e una finestra senza cornice non si chiude
        if (su || !(con & 1) || NSApp.isActive) [NSApp postEvent:e atStart:NO]; else if (*t == 'w') [finestra.delegate windowShouldClose:finestra]; else [NSApp.mainMenu performKeyEquivalent:e];
    }
}
/// Com'e' messa: attiva, finestra in vista, icona nella barra, nel Dock.
int mac_come(void) { return (NSApp.isActive ? 1 : 0) | (finestra.isVisible ? 2 : 0) | (icona ? 4 : 0) | (NSApp.activationPolicy == NSApplicationActivationPolicyRegular ? 8 : 0); }

/// Cio' che e' stato copiato: 0 testo o niente, 1 file (i percorsi, uno per riga), 2 un'immagine, in PNG. `dati` va liberato.
int mac_copiato(uint8_t **dati, size_t *quanti) {
    @autoreleasepool {
        NSPasteboard *a = NSPasteboard.generalPasteboard;
        NSArray<NSURL *> *file = [a readObjectsForClasses:@[NSURL.class] options:@{NSPasteboardURLReadingFileURLsOnlyKey: @YES}];
        NSData *d = nil;
        int che = 2;
        if (file.count) { che = 1; d = [[[file valueForKey:@"path"] componentsJoinedByString:@"\n"] dataUsingEncoding:NSUTF8StringEncoding]; }
        else if (![a availableTypeFromArray:@[NSPasteboardTypeString]]) {
            d = [a dataForType:NSPasteboardTypePNG];
            NSData *t = d ? nil : [a dataForType:NSPasteboardTypeTIFF];
            if (t) d = [[NSBitmapImageRep imageRepWithData:t] representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        }
        if (!d.length || !(*dati = malloc(d.length))) return 0;
        memcpy(*dati, d.bytes, d.length);
        *quanti = d.length;
        return che;
    }
}

// gli appunti di una prova: separati, quelli della persona non si toccano

static NSPasteboard *finti;
static id appunti_finti(id s, SEL c) { return finti; }
void mac_appunti_finti(void) {
    finti = [NSPasteboard pasteboardWithUniqueName];
    method_setImplementation(class_getClassMethod(NSPasteboard.class, @selector(generalPasteboard)), (IMP)appunti_finti);
}
/// 1 il file, 2 la sua immagine in PNG, 3 in TIFF, come gli screenshot.
void mac_copia(const char *p, int che) {
    @autoreleasepool {
        NSURL *f = [NSURL fileURLWithPath:testo(p)];
        [finti clearContents];
        if (che == 1) { [finti writeObjects:@[f]]; return; }
        NSData *t = [[NSImage alloc] initWithContentsOfURL:f].TIFFRepresentation;
        if (che == 3) [finti setData:t forType:NSPasteboardTypeTIFF];
        else [finti setData:[[NSBitmapImageRep imageRepWithData:t] representationUsingType:NSBitmapImageFileTypePNG properties:@{}] forType:NSPasteboardTypePNG];
    }
}
/// Il testo che c'e', se e' cambiato da `visto`. Va liberato.
char *mac_appunti(int64_t *visto) {
    @autoreleasepool {
        if (finti.changeCount == *visto) return NULL;
        *visto = finti.changeCount;
        NSString *t = [finti stringForType:NSPasteboardTypeString];
        return t ? strdup(t.UTF8String) : NULL;
    }
}

// ---- i filmati: li legge AVFoundation, i quadri li disegna la finestra. Si usano da un filo a parte; il lettore vive sul principale.

@interface Filmato : NSObject { @public AVPlayer *l; AVPlayerItemVideoOutput *u; id fine; int largo, alto, giri; BOOL finito; double durata; }
@end
@implementation Filmato
@end

static void sul_principale(dispatch_block_t f) { if (NSThread.isMainThread) f(); else dispatch_sync(dispatch_get_main_queue(), f); }

/// NULL se macOS non lo sa leggere. `lato`: quanto e' lungo al massimo. `gira`: alla fine ricomincia. `largo` e `alto`: dei quadri.
void *mac_filmato(const char *p, int lato, bool muto, bool gira, int *largo, int *alto) {
    @autoreleasepool {
        AVURLAsset *a = [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:testo(p)] options:nil];
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
        AVAssetTrack *t = a.playable ? [a tracksWithMediaType:AVMediaTypeVideo].firstObject : nil;
        if (!t) return NULL;
        CGAffineTransform m = t.preferredTransform;
        CGSize n = t.naturalSize;
        double durata = CMTimeGetSeconds(a.duration);
#pragma clang diagnostic pop
        if (n.width < 1 || n.height < 1) return NULL;
        double k = MIN(1, lato / MAX(n.width, n.height));
        int w = MAX(2, (int)(n.width * k) & ~1), h = MAX(2, (int)(n.height * k) & ~1);
        Filmato *f = [Filmato new];
        // chi filma col telefono in piedi manda quadri coricati, e quanto girarli
        f->giri = ((int)lround(atan2(m.b, m.a) / M_PI_2) + 4) % 4;
        f->largo = *largo = f->giri % 2 ? h : w;
        f->alto = *alto = f->giri % 2 ? w : h;
        f->durata = isfinite(durata) ? durata : 0;
        sul_principale(^{
            f->u = [[AVPlayerItemVideoOutput alloc] initWithPixelBufferAttributes:@{(id)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_32BGRA), (id)kCVPixelBufferWidthKey: @(w), (id)kCVPixelBufferHeightKey: @(h)}];
            AVPlayerItem *i = [AVPlayerItem playerItemWithAsset:a];
            [i addOutput:f->u];
            f->l = [AVPlayer playerWithPlayerItem:i];
            f->l.muted = muto;
            f->l.actionAtItemEnd = gira ? AVPlayerActionAtItemEndNone : AVPlayerActionAtItemEndPause;
            f->l.preventsDisplaySleepDuringVideoPlayback = !gira;
            __weak Filmato *lui = f;
            f->fine = [NSNotificationCenter.defaultCenter addObserverForName:AVPlayerItemDidPlayToEndTimeNotification object:i queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *x) {
                Filmato *f = lui;
                if (!f) return;
                if (gira) [f->l seekToTime:kCMTimeZero]; else f->finito = YES;
            }];
            [f->l play];
        });
        return (void *)CFBridgingRetain(f);
    }
}

/// Un audio, da suonare con gli stessi ordini dei filmati. NULL se macOS non lo sa leggere.
void *mac_audio(const char *p, double veloce, bool muto) {
    @autoreleasepool {
        AVURLAsset *a = [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:testo(p)] options:nil];
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
        if (!a.playable || ![a tracksWithMediaType:AVMediaTypeAudio].count) return NULL;
        double durata = CMTimeGetSeconds(a.duration);
#pragma clang diagnostic pop
        Filmato *f = [Filmato new];
        f->durata = isfinite(durata) ? durata : 0;
        sul_principale(^{
            AVPlayerItem *i = [AVPlayerItem playerItemWithAsset:a];
            i.audioTimePitchAlgorithm = AVAudioTimePitchAlgorithmTimeDomain;   // piu' veloce, ma con la stessa voce
            f->l = [AVPlayer playerWithPlayerItem:i];
            f->l.muted = muto;
            f->l.defaultRate = veloce;
            __weak Filmato *lui = f;
            f->fine = [NSNotificationCenter.defaultCenter addObserverForName:AVPlayerItemDidPlayToEndTimeNotification object:i queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *x) { Filmato *f = lui; if (f) f->finito = YES; }];
            [f->l play];
        });
        return (void *)CFBridgingRetain(f);
    }
}

bool mac_filmato_finito(void *v) {
    Filmato *f = (__bridge Filmato *)v;
    __block bool si;
    sul_principale(^{ si = f->finito; });
    return si;
}

/// Il quadro di adesso, se e' nuovo: largo * alto * 4 byte, RGBA.
bool mac_filmato_quadro(void *v, uint8_t *dove) {
    @autoreleasepool {
        Filmato *f = (__bridge Filmato *)v;
        CMTime ora = [f->u itemTimeForHostTime:CACurrentMediaTime()];
        if (![f->u hasNewPixelBufferForItemTime:ora]) return false;
        CVPixelBufferRef q = [f->u copyPixelBufferForItemTime:ora itemTimeForDisplay:NULL];
        if (!q) return false;
        CVPixelBufferLockBaseAddress(q, kCVPixelBufferLock_ReadOnly);
        vImage_Buffer da = {CVPixelBufferGetBaseAddress(q), CVPixelBufferGetHeight(q), CVPixelBufferGetWidth(q), CVPixelBufferGetBytesPerRow(q)}, a = {dove, f->alto, f->largo, (size_t)f->largo * 4};
        bool bene = da.data && (f->giri % 2 ? da.width == a.height && da.height == a.width : da.width == a.width && da.height == a.height);
        if (bene) {
            const uint8_t rgba[4] = {2, 1, 0, 3}, nero[4] = {0, 0, 0, 255};
            // vImage conta i giri in senso antiorario
            if (f->giri) { bene = vImageRotate90_ARGB8888(&da, &a, (4 - f->giri) % 4, nero, kvImageNoFlags) == kvImageNoError; da = a; }
            if (bene) bene = vImagePermuteChannels_ARGB8888(&da, &a, rgba, kvImageNoFlags) == kvImageNoError;
        }
        CVPixelBufferUnlockBaseAddress(q, kCVPixelBufferLock_ReadOnly);
        CVPixelBufferRelease(q);
        return bene;
    }
}

/// Falso se si e' rotto.
bool mac_filmato_punto(void *v, double *tempo, double *durata, bool *corre) {
    Filmato *f = (__bridge Filmato *)v;
    __block bool bene;
    sul_principale(^{ bene = f->l.currentItem.status != AVPlayerItemStatusFailed; *tempo = CMTimeGetSeconds(f->l.currentTime); *corre = f->l.rate != 0; });
    if (!isfinite(*tempo)) *tempo = 0;
    *durata = f->durata;
    return bene;
}

/// cosa: 0 pausa, o di nuovo via (alla fine, da capo); 1 vai a quel punto, da 0 a 1; 2 muto; 3 fermo; 4 via; 5 a che velocita'
void mac_filmato_ordine(void *v, int cosa, double q) {
    Filmato *f = (__bridge Filmato *)v;
    sul_principale(^{
        if (cosa == 0 && f->finito) { f->finito = NO; [f->l seekToTime:kCMTimeZero]; [f->l play]; }
        else if (cosa == 0) { if (f->l.rate == 0) [f->l play]; else [f->l pause]; }
        else if (cosa == 1) { f->finito = NO; [f->l seekToTime:CMTimeMakeWithSeconds(MIN(MAX(q, 0), 1) * f->durata, 600) toleranceBefore:kCMTimeZero toleranceAfter:kCMTimeZero]; }
        else if (cosa == 2) f->l.muted = q != 0;
        else if (cosa == 3) [f->l pause];
        else if (cosa == 4) [f->l play];
        else if (cosa == 5) { f->l.defaultRate = q; if (f->l.rate != 0) f->l.rate = q; }
    });
}

void mac_filmato_via(void *v) {
    Filmato *f = CFBridgingRelease(v);
    sul_principale(^{ [NSNotificationCenter.defaultCenter removeObserver:f->fine]; [f->l pause]; if (f->u) [f->l.currentItem removeOutput:f->u]; [f->l replaceCurrentItemWithPlayerItem:nil]; f->l = nil; f->u = nil; });
}

// ---- il microfono, per i vocali. Da un filo suo

/// 0 non si sa ancora, 1 si', 2 no.
int mac_microfono_permesso(void) {
    AVAuthorizationStatus s = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
    return s == AVAuthorizationStatusAuthorized ? 1 : s == AVAuthorizationStatusNotDetermined ? 0 : 2;
}
/// Fa comparire la domanda di macOS. Non aspetta la risposta.
void mac_microfono_chiedi(void) { [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL si) { (void)si; }]; }

@interface Microfono : NSObject { @public AudioQueueRef coda; NSMutableData *preso; }
@end
@implementation Microfono
@end

static void sentito(void *lui, AudioQueueRef coda, AudioQueueBufferRef b, const AudioTimeStamp *q, UInt32 n, const AudioStreamPacketDescription *d) {
    Microfono *m = (__bridge Microfono *)lui;
    @synchronized (m) { [m->preso appendBytes:b->mAudioData length:b->mAudioDataByteSize]; }
    AudioQueueEnqueueBuffer(coda, b, 0, NULL);
}

/// Accende il microfono scelto nelle Impostazioni: 16 bit, un canale, `hz`; converte macOS. NULL se non c'e' o non parte.
void *mac_microfono(double hz) {
    @autoreleasepool {
        if (![AVCaptureDevice defaultDeviceWithMediaType:AVMediaTypeAudio]) return NULL;
        Microfono *m = [Microfono new];
        m->preso = [NSMutableData new];
        AudioStreamBasicDescription forma = {.mSampleRate = hz, .mFormatID = kAudioFormatLinearPCM, .mFormatFlags = kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked,
            .mBytesPerPacket = 2, .mFramesPerPacket = 1, .mBytesPerFrame = 2, .mChannelsPerFrame = 1, .mBitsPerChannel = 16};
        if (AudioQueueNewInput(&forma, sentito, (__bridge void *)m, NULL, NULL, 0, &m->coda)) return NULL;
        bool bene = true;
        for (int i = 0; i < 4 && bene; i++) {
            AudioQueueBufferRef b;
            bene = !AudioQueueAllocateBuffer(m->coda, (UInt32)(hz / 25) * 2, &b) && !AudioQueueEnqueueBuffer(m->coda, b, 0, NULL);
        }
        if (!bene || AudioQueueStart(m->coda, NULL)) { AudioQueueDispose(m->coda, true); return NULL; }
        return (void *)CFBridgingRetain(m);
    }
}
/// Cio' che si e' sentito dall'ultima volta, al massimo `posti` campioni. Dice quanti.
int mac_microfono_leggi(void *v, int16_t *dove, int posti) {
    Microfono *m = (__bridge Microfono *)v;
    @synchronized (m) {
        NSUInteger n = MIN(m->preso.length / 2, (NSUInteger)posti);
        [m->preso getBytes:dove length:n * 2];
        [m->preso replaceBytesInRange:NSMakeRange(0, n * 2) withBytes:NULL length:0];
        return (int)n;
    }
}
void mac_microfono_via(void *v) { Microfono *m = CFBridgingRelease(v); AudioQueueStop(m->coda, true); AudioQueueDispose(m->coda, true); }
