// L'INCASSO: la meta' che gira dentro la copia di Discord (`libincasso.dylib`), per farne una parte di THE CHAT. L'altra e' `discord.m`.
// Tocca solo la finestra: niente icona nel Dock, niente vita propria, e il suo disegno si puo' mostrare dentro la finestra di THE CHAT.
// Non legge messaggi ne' tasti scritti, non parla con la rete e non cambia cio' che Discord fa.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#import <ApplicationServices/ApplicationServices.h>
#import <objc/runtime.h>

/// Da THE CHAT: chi e' e quale finestra, mettersi subito sotto la sua, diventare invisibile o tornare visibile, chiudersi.
enum { CHI = 1, SOTTO, VELO, VIA };
/// A THE CHAT: il trascinamento dalla barra di Discord, le scorciatoie della finestra, i non letti.
enum { PRESA = 1, MUOVI, MOLLA, RIEMPI, RIDUCI, CHIUDI, NASCONDI, ESCI, BOLLINO, VISORE };

@interface CAContext : NSObject
+ (instancetype)remoteContextWithOptions:(NSDictionary *)o;
@property (strong) CALayer *layer;
@property (readonly) uint32_t contextId;
@end

static NSWindow *sua;           // la finestra principale: lo dice THE CHAT
static pid_t casa;
static CFMessagePortRef verso;
static NSString *bollino = @"";
static BOOL tira;
static dispatch_source_t guardia;

static void di(int cosa, NSString *t) {
    if (!verso || !CFMessagePortIsValid(verso)) {
        if (verso) CFRelease(verso);
        verso = CFMessagePortCreateRemote(NULL, (__bridge CFStringRef)[NSString stringWithFormat:@"it.thechat.mac.discord.casa.%d", casa]);
    }
    if (verso) CFMessagePortSendRequest(verso, cosa, (__bridge CFDataRef)[t ?: @"" dataUsingEncoding:NSUTF8StringEncoding], .05, 0, NULL, NULL);
}

static CAContext *contesto;
static CALayer *tela;
static BOOL staccato, mostrata, foto;
static void mostrale(void);
static double vista_foto;

/// IL DISEGNO si stacca dalla sua finestra e va in un contesto suo, che THE CHAT ospita. Lasciandolo nella finestra si vedrebbe lo stesso, ma
/// quella e' coperta: macOS non aggiorna lo schermo quando cambia, e Discord va a scatti o sembra fermo.
static void stacca(void) {
    CALayer *l = sua.contentView.layer;
    if (!l || !tela || !staccato) return;
    NSSize m = sua.contentView.superview.bounds.size;
    [CATransaction begin];
    CATransaction.disableActions = YES;
    if (!CGSizeEqualToSize(tela.bounds.size, m)) tela.frame = CGRectMake(0, 0, m.width, m.height);
    if (l.superlayer != tela) [tela addSublayer:l];
    [CATransaction commit];
}
static void riattacca(void) {
    CALayer *l = sua.contentView.layer, *su = sua.contentView.superview.layer;
    staccato = NO;
    if (!l || !su || l.superlayer != tela) return;
    [CATransaction begin];
    CATransaction.disableActions = YES;
    [su insertSublayer:l atIndex:(unsigned)MIN(1, su.sublayers.count)];
    [CATransaction commit];
}

/// Chiudersi, ma non da dentro la coda principale: Discord prima mette via le sue cose proprio li', e aspetterebbe 15 secondi a vuoto.
static void basta(void) { [NSApp performSelector:@selector(terminate:) withObject:nil afterDelay:0]; }

/// THE CHAT finisce, anche male: Discord, che non ha piu' un posto dove vedersi, si chiude.
static void segui(pid_t p) {
    if (p <= 0 || p == casa) return;
    casa = p;
    if (verso) { CFRelease(verso); verso = NULL; }
    if (guardia) dispatch_source_cancel(guardia);
    guardia = dispatch_source_create(DISPATCH_SOURCE_TYPE_PROC, p, DISPATCH_PROC_EXIT, dispatch_get_main_queue());
    dispatch_source_set_event_handler(guardia, ^{ basta(); });
    dispatch_resume(guardia);
    if (kill(p, 0)) basta();
}

static CFDataRef arriva(CFMessagePortRef da, SInt32 cosa, CFDataRef d, void *x) {
    NSArray<NSString *> *v = [[[NSString alloc] initWithData:(__bridge NSData *)d encoding:NSUTF8StringEncoding] componentsSeparatedByString:@" "];
    switch (cosa) {
        case CHI: {
            segui(v.firstObject.intValue);
            NSWindow *f = [NSApp windowWithWindowNumber:v.lastObject.integerValue];
            if (f) sua = f;
            if (sua && !contesto) {
                contesto = [NSClassFromString(@"CAContext") remoteContextWithOptions:@{}];
                tela = [CALayer layer];
                contesto.layer = tela;
            }
            stacca();
            return CFBridgingRetain([[NSString stringWithFormat:@"%u %d %@", contesto.contextId, foto, bollino] dataUsingEncoding:NSUTF8StringEncoding]);
        }
        case SOTTO: [sua orderWindow:NSWindowBelow relativeTo:v.firstObject.integerValue]; break;
        case VELO:
            // invisibile, ma il mouse lo prende lei: va detto, o macOS lo farebbe passare sotto
            sua.ignoresMouseEvents = NO;
            if (v.firstObject.intValue) { staccato = YES; stacca(); } else riattacca();
            mostrale();
            sua.alphaValue = v.firstObject.intValue ? .01 : 1;
            break;
        case VIA: basta(); break;
    }
    return NULL;
}

/// LE FOTO. Discord le apre su tutta la finestra e le misura su quella: THE CHAT gliela lascia intera finche' sono aperte. Che il visore c'e' lo dice la
/// libreria del tema ogni volta che lo dispone; che non c'e' piu' non lo dice nessuno: dopo un clic o un tasto si fa ridisporre tutto, e si guarda.
static void ridisponi(void) {
    // per GPUI e' il segno di rifare la finestra da capo; non cambia chi e' davanti
    if ([sua.delegate respondsToSelector:@selector(windowDidBecomeKey:)]) [sua.delegate windowDidBecomeKey:[NSNotification notificationWithName:NSWindowDidBecomeKeyNotification object:sua]];
}
/// A foto aperta la libreria del tema toglie i margini che tengono nel riquadro cio' che si apre sopra: percio' si ridispone, all'andata e al ritorno.
static void aperta_foto(BOOL si) { if (foto != si) { foto = si; ridisponi(); di(VISORE, si ? @"1" : @"0"); } }
__attribute__((visibility("default"))) bool thechat_foto(void) { return foto; }
__attribute__((visibility("default"))) void thechat_visore(void) {
    vista_foto = CACurrentMediaTime();
    if (!foto && staccato) dispatch_async(dispatch_get_main_queue(), ^{ aperta_foto(YES); });
}
static void guarda_foto(double fra) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, fra * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        if (!foto) return;
        double da = CACurrentMediaTime();
        ridisponi();
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 150 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ if (vista_foto < da) aperta_foto(NO); });
    });
}

/// Finche' THE CHAT non l'ha presa, la finestra di Discord c'e' ma non si vede: non appare per conto suo per poi saltare al suo posto.
static void (*ordina)(id, SEL, NSWindowOrderingMode, NSInteger);
static void ordina_noi(id s, SEL c, NSWindowOrderingMode m, NSInteger n) { if (!mostrata && m != NSWindowOut) [s setAlphaValue:0]; ordina(s, c, m, n); }
static void (*opaca)(id, SEL, CGFloat);
static void opaca_noi(id s, SEL c, CGFloat a) { opaca(s, c, mostrata ? a : 0); }
static void mostrale(void) {
    if (mostrata) return;
    mostrata = YES;
    for (NSWindow *f in NSApp.windows) if (f != sua) f.alphaValue = 1;
}

static BOOL (*politica)(id, SEL, NSApplicationActivationPolicy);
static BOOL senza_dock(id s, SEL c, NSApplicationActivationPolicy p) { return politica(s, c, p == NSApplicationActivationPolicyRegular ? NSApplicationActivationPolicyAccessory : p); }
static void (*trascina)(id, SEL, NSEvent *);
static void trascina_noi(id s, SEL c, NSEvent *e) { if (s != sua || !casa) return trascina(s, c, e); tira = YES; di(PRESA, nil); }
static void (*ingrandisci)(id, SEL, id);
static void ingrandisci_noi(id s, SEL c, id x) { if (s == sua) di(RIEMPI, nil); else ingrandisci(s, c, x); }
static void (*riduci)(id, SEL, id);
static void riduci_noi(id s, SEL c, id x) { if (s == sua) di(RIDUCI, nil); else riduci(s, c, x); }
static void (*segna)(id, SEL, NSString *);
static void segna_noi(id s, SEL c, NSString *t) { segna(s, c, t); if (s == NSApp.dockTile) { bollino = [t copy] ?: @""; di(BOLLINO, bollino); } }

static IMP al_posto(Class k, SEL s, IMP noi) { Method m = class_getInstanceMethod(k, s); return m ? method_setImplementation(m, noi) : NULL; }

static NSEvent *passa(NSEvent *e) {
    if (foto && (e.type == NSEventTypeLeftMouseUp || e.type == NSEventTypeKeyDown)) { guarda_foto(.15); guarda_foto(.7); }
    if (e.type == NSEventTypeLeftMouseDragged) { if (!tira) return e; di(MUOVI, nil); return nil; }
    if (e.type == NSEventTypeLeftMouseUp) { if (tira) { tira = NO; di(MOLLA, nil); } return e; }
    // le quattro scorciatoie che macOS da' a ogni finestra: qui la finestra e' quella di THE CHAT
    if (!sua || e.window != sua || (e.modifierFlags & NSEventModifierFlagDeviceIndependentFlagsMask & ~NSEventModifierFlagCapsLock) != NSEventModifierFlagCommand) return e;
    NSUInteger q = [@"mwhq" rangeOfString:e.charactersIgnoringModifiers.lowercaseString].location;
    if (q == NSNotFound || e.charactersIgnoringModifiers.length != 1) return e;
    di((int[]){RIDUCI, CHIUDI, NASCONDI, ESCI}[q], nil);
    return nil;
}

__attribute__((constructor)) static void entra(void) {
    const char *p = getenv("THECHAT_CASA");
    // i programmi che Discord apre ereditano l'ambiente: l'incasso e' solo per lui
    if (!p || !(getenv("THECHAT_INCASSO_PROVA") || [NSBundle.mainBundle.bundleIdentifier hasPrefix:@"com.hnc.Discord"])) return;
    pid_t lei = atoi(p);
    unsetenv("THECHAT_CASA");
    ProcessSerialNumber io = {0, kCurrentProcess};
    TransformProcessType(&io, kProcessTransformToUIElementApplication);
    politica = (void *)al_posto(NSApplication.class, @selector(setActivationPolicy:), (IMP)senza_dock);
    ordina = (void *)al_posto(NSWindow.class, @selector(orderWindow:relativeTo:), (IMP)ordina_noi);
    opaca = (void *)al_posto(NSWindow.class, @selector(setAlphaValue:), (IMP)opaca_noi);
    // se THE CHAT non la prende, meglio fuori posto che invisibile
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ if (!mostrata) { mostrale(); sua.alphaValue = 1; } });
    trascina = (void *)al_posto(NSWindow.class, @selector(performWindowDragWithEvent:), (IMP)trascina_noi);
    ingrandisci = (void *)al_posto(NSWindow.class, @selector(zoom:), (IMP)ingrandisci_noi);
    riduci = (void *)al_posto(NSWindow.class, @selector(miniaturize:), (IMP)riduci_noi);
    segna = (void *)al_posto(NSDockTile.class, @selector(setBadgeLabel:), (IMP)segna_noi);
    // il programma si presenta a macOS dopo di noi, e torna nel Dock: lo si ridice appena e' partito
    void (^fuori)(NSNotification *) = ^(NSNotification *n) { [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory]; };
    for (NSString *n in @[NSApplicationWillFinishLaunchingNotification, NSApplicationDidFinishLaunchingNotification]) [NSNotificationCenter.defaultCenter addObserverForName:n object:nil queue:nil usingBlock:fuori];
    dispatch_async(dispatch_get_main_queue(), ^{
        if (NSApp.activationPolicy == NSApplicationActivationPolicyRegular) fuori(nil);
        segui(lei);
        CFMessagePortRef qui = CFMessagePortCreateLocal(NULL, (__bridge CFStringRef)[NSString stringWithFormat:@"it.thechat.mac.discord.ospite.%d", getpid()], arriva, NULL, NULL);
        if (!qui) return;
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowDidResizeNotification object:nil queue:nil usingBlock:^(NSNotification *n) { if (n.object == sua) stacca(); }];
        CFRunLoopAddSource(CFRunLoopGetMain(), CFMessagePortCreateRunLoopSource(NULL, qui, 0), kCFRunLoopCommonModes);
        [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDragged | NSEventMaskLeftMouseUp | NSEventMaskKeyDown handler:^NSEvent *(NSEvent *e) { return passa(e); }];
    });
}
