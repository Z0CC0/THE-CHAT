// DISCORD DENTRO LA FINESTRA, solo nell'edizione con Discord (`--features discord`). La sua finestra sta dietro a quella di THE CHAT, che
// le apre davanti un buco: i clic e la tastiera vanno a Discord, la cornice e i bordi sono di THE CHAT. Non si legge niente di cio' che mostra.
// Nella copia che apriamo noi c'e' anche `incasso.m`: la finestra di Discord diventa invisibile e il suo disegno si vede dentro la nostra
// (`quadro`), cosi' quando THE CHAT si muove non c'e' niente che la insegue. Con un Discord aperto da altri resta il solo buco.
#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>
#import <QuartzCore/QuartzCore.h>
#import <Security/Security.h>

/// Come sta: lo riceve `discord.rs`.
enum { DENTRO, MANCA, PERMESSO, SPENTO, ARRIVA, GUARDALO, VESTITO, NUDO, NON_LETTI };   // l'ultimo: si e' chiamato Discord da fuori, e va mostrato
typedef void (*Dice)(int stato, double largo, double alto);

static Dice dice;
static NSView *vista;
static NSWindow *casa;
static NSRect posto;            // dove sta il riquadro, in punti, dall'angolo in alto a sinistra della finestra
static NSRect lato;             // il pezzo di barra laterale coi suoi server, se ha il tema; vuoto se no
static double raggio;
static BOOL acceso, aperto;     // si guarda Discord; il buco c'e'
static pid_t finto;             // nelle prove, il finto Discord
static pid_t di_chi;
static AXUIElementRef sua;      // la finestra di Discord
static NSInteger sua_n;         // e il suo numero per macOS
static NSRect prima;            // dov'era, per rimetterla
static BOOL nascosto;           // l'abbiamo nascosto noi
static NSTimer *ronda;
static NSArray *ascolti;
static int detto = -1;
static CGSize minimo;
static BOOL era_opaca;        // com'era la finestra senza buco
static NSColor *era_sfondo;
static BOOL fermo;            // l'ha chiuso l'utente: non si riapre da solo
static int attese;            // giri passati ad aspettarne la finestra
static int fretta;            // giri svelti che restano
static NSDate *lanciato;
static NSWindow *fondo;       // nero, dietro a Discord: se resta indietro di un attimo non si vede la scrivania
static BOOL preso;            // e' gia' stato nel riquadro
static BOOL trascina;         // THE CHAT si sta spostando, e lo fa muovere lei
static NSPoint presa;         // da dove e' partito il mouse
static NSRect partenza, piccola;   // la finestra a inizio trascinamento; e prima di riempire lo schermo
static id tasti;

// cio' che ci si dice con `incasso.m`: gli stessi numeri
enum { CHI = 1, SOTTO, VELO, VIA };
enum { PRESA = 1, MUOVI, MOLLA, RIEMPI, RIDUCI, CHIUDI, NASCONDI, ESCI, BOLLINO, VISORE };
@interface CALayerHost : CALayer @property uint32_t contextId; @end
@interface Quadro : NSView @end
@implementation Quadro
- (NSView *)hitTest:(NSPoint)p { return nil; }
@end
static BOOL nostra;           // e' la copia aperta da noi, con l'incasso dentro
static CFMessagePortRef verso;
static Quadro *quadro;        // dove si vede il disegno di Discord, sopra al buco
static CALayerHost *ospite;
static BOOL velata;
static BOOL foto;             // in Discord c'e' una foto aperta: la finestra e' tutta sua
static pid_t salutato;        // gli si e' detto di chiudersi: non e' piu' lui
static NSDate *salutato_da;
static NSDate *muto;          // da quando non risponde
static BOOL ripreso;
static BOOL riposa;           // la finestra si sta chiudendo: sparisce un attimo dopo, e intanto Discord non va riaperto

static NSArray<NSString *> *nomi(void) { return @[@"com.hnc.Discord", @"com.hnc.DiscordPTB", @"com.hnc.DiscordCanary", @"com.hnc.DiscordDevelopment"]; }

/// Quello acceso. Se ce n'e' piu' d'uno, quello che si e' gia' preso.
static NSRunningApplication *in_corso(void) {
    if (finto) return finto > 0 ? [NSRunningApplication runningApplicationWithProcessIdentifier:finto] : nil;
    NSRunningApplication *a = di_chi ? [NSRunningApplication runningApplicationWithProcessIdentifier:di_chi] : nil;
    if (a && !a.terminated && [nomi() containsObject:a.bundleIdentifier ?: @""]) return a;
    for (NSString *n in nomi()) for (a in [NSRunningApplication runningApplicationsWithBundleIdentifier:n]) if (a.processIdentifier != salutato) return a;
    return nil;
}
/// Dove stanno la copia di Discord col tema e i file del tema.
static NSString *casa_tema(void) { return [NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES).firstObject stringByAppendingPathComponent:@"THE CHAT Discord"]; }
/// Quello dell'utente, mai la nostra copia: hanno lo stesso nome per macOS.
static NSURL *installato(void) {
    for (NSString *n in nomi())
        for (NSURL *u in [NSWorkspace.sharedWorkspace URLsForApplicationsWithBundleIdentifier:n])
            if (![u.path hasPrefix:casa_tema()] && ![u.path containsString:@"/.Trash/"]) return u;
    return nil;
}

static NSString *libreria(NSString *n) {
    NSString *p = [NSBundle.mainBundle.resourcePath stringByAppendingFormat:@"/discord/%@.dylib", n];
    return [NSFileManager.defaultManager fileExistsAtPath:p] ? p : nil;
}

/// Un programma firmato col «runtime» protetto di Apple non carica librerie d'altri: la copia partirebbe senza incasso e senza tema.
/// Non gli si toglie la firma: si apre quello installato, che si vede nel riquadro com'e'.
static BOOL accetta(NSURL *u) {
    SecStaticCodeRef c = NULL;
    CFDictionaryRef d = NULL;
    BOOL si = YES;
    if (!SecStaticCodeCreateWithPath((__bridge CFURLRef)u, kSecCSDefaultFlags, &c) && !SecCodeCopySigningInformation(c, kSecCSDefaultFlags, &d))
        si = !([((__bridge NSDictionary *)d)[(id)kSecCodeInfoFlags] unsignedIntValue] & kSecCodeSignatureRuntime);
    if (d) CFRelease(d);
    if (c) CFRelease(c);
    return si;
}

/// LA COPIA. Il Discord installato non si tocca: se ne tiene una copia (su questo disco non occupa altro posto) e la si apre con accanto
/// l'incasso e la libreria di Sunbird ridotta al solo aspetto (`discord-tema/`). Torna la copia pronta, e in `amb` come aprirla.
static NSURL *col_tema(NSURL *suo, NSDictionary **amb) {
    NSFileManager *f = NSFileManager.defaultManager;
    NSString *qui = [NSBundle.mainBundle.resourcePath stringByAppendingPathComponent:@"discord"], *incasso = libreria(@"libincasso"), *tema = libreria(@"libphoenix");
    if (!incasso || !accetta(suo)) return nil;
    NSString *casa_sua = casa_tema(), *aspetto = [casa_sua stringByAppendingPathComponent:@"aspetto"], *nota = [casa_sua stringByAppendingPathComponent:@"copia.txt"];
    NSURL *copia = [NSURL fileURLWithPath:[casa_sua stringByAppendingPathComponent:suo.lastPathComponent]];
    [f createDirectoryAtPath:aspetto withIntermediateDirectories:YES attributes:@{NSFilePosixPermissions: @0700} error:nil];
    NSBundle *b = [NSBundle bundleWithURL:suo];
    NSDate *fatto = [f attributesOfItemAtPath:b.executablePath error:nil].fileModificationDate;
    NSString *quale = [NSString stringWithFormat:@"%@ %@ %.0f", suo.path, b.infoDictionary[@"CFBundleVersion"], fatto.timeIntervalSince1970];
    if (![quale isEqual:[NSString stringWithContentsOfFile:nota encoding:NSUTF8StringEncoding error:nil]] || ![f fileExistsAtPath:copia.path]) {
        [f removeItemAtPath:nota error:nil];
        [f removeItemAtURL:copia error:nil];
        if (![f copyItemAtURL:suo toURL:copia error:nil]) return nil;
        [quale writeToFile:nota atomically:YES encoding:NSUTF8StringEncoding error:nil];
    }
    if (tema) for (NSString *n in @[@"themes", @"themes.json"]) {
        NSString *verso = [aspetto stringByAppendingPathComponent:n];
        [f removeItemAtPath:verso error:nil];
        [f copyItemAtPath:[qui stringByAppendingPathComponent:n] toPath:verso error:nil];
    }
    *amb = @{@"DYLD_INSERT_LIBRARIES": tema ? [NSString stringWithFormat:@"%@:%@", incasso, tema] : incasso, @"PHOENIX_HOME": aspetto, @"THECHAT_CASA": @(getpid()).stringValue};
    return copia;
}

static void lascia_sua(void) { if (sua) CFRelease(sua); sua = NULL; sua_n = 0; preso = NO; velata = NO; casa.movable = YES; }

/// Una parola all'incasso. Con `torna` ne aspetta la risposta, per poco: un Discord impegnato non deve fermare THE CHAT.
static NSString *digli(int cosa, NSString *t, BOOL torna) {
    if (!nostra || !di_chi) return nil;
    if (verso && !CFMessagePortIsValid(verso)) { CFRelease(verso); verso = NULL; }
    if (!verso) verso = CFMessagePortCreateRemote(NULL, (__bridge CFStringRef)[NSString stringWithFormat:@"it.thechat.mac.discord.ospite.%d", di_chi]);
    if (!verso) return nil;
    CFDataRef r = NULL;
    // si aspetta in un modo solo nostro: in quello normale passerebbero altri eventi a meta' di uno, e winit si ferma
    SInt32 e = CFMessagePortSendRequest(verso, cosa, (__bridge CFDataRef)[t dataUsingEncoding:NSUTF8StringEncoding], .05, torna ? .1 : 0, torna ? CFSTR("it.thechat.mac.discord.risposta") : NULL, &r);
    if (e != kCFMessagePortSuccess) return nil;
    return torna ? [[NSString alloc] initWithData:CFBridgingRelease(r) encoding:NSUTF8StringEncoding] : @"";
}
static void velo(BOOL si) { if (velata != si && digli(VELO, si ? @"1" : @"0", NO)) velata = si; }
static void non_letti(NSString *t) { dice(NON_LETTI, t.length ? MAX(1, t.intValue) : 0, 0); }

/// Prende il disegno della finestra di Discord. Puo' cambiare da solo (un'altra scheda video): si richiede a ogni giro.
static void prendi_disegno(void) {
    static double salta;
    double ora = CFAbsoluteTimeGetCurrent();
    if (!nostra || !sua_n || ora < salta) return;
    NSString *r = digli(CHI, [NSString stringWithFormat:@"%d %ld", getpid(), (long)sua_n], YES);
    if (!r) { salta = ora + .5; return; }
    muto = nil;
    NSArray<NSString *> *pezzi = [r componentsSeparatedByString:@" "];
    uint32_t n = (uint32_t)strtoul(r.UTF8String, NULL, 10);
    if (pezzi.count > 2) { foto = pezzi[1].intValue; non_letti(pezzi[2]); }
    if (!n || n == ospite.contextId) return;
    [CATransaction begin];
    CATransaction.disableActions = YES;
    if (!quadro) {
        quadro = [[Quadro alloc] initWithFrame:vista.frame];
        quadro.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
        quadro.layer = [CALayer layer];
        quadro.wantsLayer = YES;
        quadro.layer.backgroundColor = NSColor.blackColor.CGColor;
        quadro.hidden = YES;
        [vista.superview addSubview:quadro positioned:NSWindowAbove relativeTo:vista];
    }
    [ospite removeFromSuperlayer];
    ospite = [CALayerHost new];
    ospite.contextId = n;
    ospite.anchorPoint = CGPointZero;
    [quadro.layer addSublayer:ospite];
    [CATransaction commit];
}
static void butta_disegno(void) { foto = NO; [ospite removeFromSuperlayer]; ospite = nil; quadro.hidden = YES; if (verso) { CFRelease(verso); verso = NULL; } }

static BOOL vero(AXUIElementRef e, CFStringRef cosa) {
    CFTypeRef v = NULL;
    BOOL si = AXUIElementCopyAttributeValue(e, cosa, &v) == kAXErrorSuccess && v && CFGetTypeID(v) == CFBooleanGetTypeID() && CFBooleanGetValue(v);
    if (v) CFRelease(v);
    return si;
}
static BOOL riquadro(AXUIElementRef e, NSRect *r) {
    CFTypeRef p = NULL, q = NULL;
    BOOL si = AXUIElementCopyAttributeValue(e, kAXPositionAttribute, &p) == kAXErrorSuccess && AXUIElementCopyAttributeValue(e, kAXSizeAttribute, &q) == kAXErrorSuccess
        && AXValueGetValue(p, kAXValueCGPointType, &r->origin) && AXValueGetValue(q, kAXValueCGSizeType, &r->size);
    if (p) CFRelease(p);
    if (q) CFRelease(q);
    return si;
}

/// La finestra principale: quella normale piu' grande. Le altre (una chiamata staccata, un avviso) restano dove sono.
static AXUIElementRef cerca_sua(pid_t pid) {
    AXUIElementRef app = AXUIElementCreateApplication(pid), trovata = NULL;
    AXUIElementSetMessagingTimeout(app, .3);
    CFArrayRef tutte = NULL;
    double grande = 0;
    if (AXUIElementCopyAttributeValue(app, kAXWindowsAttribute, (CFTypeRef *)&tutte) == kAXErrorSuccess && tutte)
        for (CFIndex i = 0; i < CFArrayGetCount(tutte); i++) {
            AXUIElementRef f = CFArrayGetValueAtIndex(tutte, i);
            CFTypeRef s = NULL;
            NSRect r;
            BOOL normale = AXUIElementCopyAttributeValue(f, kAXSubroleAttribute, &s) == kAXErrorSuccess && s && CFEqual(s, kAXStandardWindowSubrole);
            if (s) CFRelease(s);
            if (normale && riquadro(f, &r) && r.size.width * r.size.height > grande) { grande = r.size.width * r.size.height; trovata = f; }
        }
    if (trovata) { CFRetain(trovata); AXUIElementSetMessagingTimeout(trovata, .3); }
    if (tutte) CFRelease(tutte);
    CFRelease(app);
    return trovata;
}

/// Il numero che macOS da' alla finestra di Discord: quella sua con quel riquadro.
static NSInteger numero(NSRect r, BOOL nascosta) {
    NSArray *l = CFBridgingRelease(CGWindowListCopyWindowInfo(nascosta ? kCGWindowListOptionAll : kCGWindowListOptionOnScreenOnly, kCGNullWindowID));
    for (NSDictionary *d in l) {
        CGRect b;
        if ([d[(id)kCGWindowOwnerPID] intValue] != di_chi || [d[(id)kCGWindowLayer] intValue] != 0) continue;
        if (CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)d[(id)kCGWindowBounds], &b) && fabs(b.origin.x - r.origin.x) < 3 && fabs(b.origin.y - r.origin.y) < 3 && fabs(b.size.width - r.size.width) < 3 && fabs(b.size.height - r.size.height) < 3) return [d[(id)kCGWindowNumber] integerValue];
    }
    return 0;
}

/// La finestra di Discord, dall'angolo in alto a sinistra di THE CHAT: il riquadro, o dalla barra laterale fino in fondo.
static NSRect intera(void) {
    if (NSIsEmptyRect(lato)) return posto;
    return NSMakeRect(lato.origin.x, posto.origin.y, NSMaxX(posto) - lato.origin.x, posto.size.height);
}

/// Il pezzo di barra laterale, fino al riquadro: in mezzo non resta una striscia che taglierebbe i menu di Discord. I due fili li fa il tema.
static NSRect fascia(void) {
    if (NSIsEmptyRect(lato)) return lato;
    return NSMakeRect(lato.origin.x, lato.origin.y, posto.origin.x - lato.origin.x, lato.size.height);
}

/// Dove va sullo schermo, contato dall'alto come fa l'Accessibilita'.
static NSRect sullo_schermo(void) {
    NSRect f = casa.frame;
    NSRect q = intera();
    double alto = NSScreen.screens.firstObject.frame.size.height;
    return NSMakeRect(f.origin.x + q.origin.x, alto - NSMaxY(f) + q.origin.y, q.size.width, q.size.height);
}

/// I tre pallini di Discord restano coperti: chiudono e riducono la finestra di THE CHAT, non quella dietro.
static NSRect pallini(NSRect lei) {
    NSRect tutti = NSZeroRect;
    for (NSString *q in @[(id)kAXCloseButtonAttribute, (id)kAXMinimizeButtonAttribute, (id)kAXZoomButtonAttribute, (id)kAXFullScreenButtonAttribute]) {
        CFTypeRef b = NULL;
        NSRect r;
        if (AXUIElementCopyAttributeValue(sua, (__bridge CFStringRef)q, &b) == kAXErrorSuccess && b && riquadro(b, &r)) tutti = NSUnionRect(tutti, r);
        if (b) CFRelease(b);
    }
    return NSIsEmptyRect(tutti) ? tutti : NSOffsetRect(NSInsetRect(tutti, -4, -4), -lei.origin.x, -lei.origin.y);
}

static void chiudi_buco(void) {
    casa.ignoresMouseEvents = NO;
    [fondo orderOut:nil];
    quadro.hidden = YES;
    if (!aperto) return;
    aperto = NO;
    vista.layer.mask = nil;
    casa.opaque = era_opaca;
    casa.backgroundColor = era_sfondo;
}
static void apri_buco(NSRect coperti) {
    NSRect tutto = vista.bounds;
    // `posto` conta dall'alto: da li' alle misure della vista, e da quelle al livello che la disegna
    NSRect (^gira)(NSRect) = ^(NSRect r) { return [vista convertRectToLayer:vista.isFlipped ? r : NSMakeRect(r.origin.x, tutto.size.height - NSMaxY(r), r.size.width, r.size.height)]; };
    CGMutablePathRef p = CGPathCreateMutable();
    CGPathAddRect(p, NULL, tutto);
    double r = MIN(raggio, MIN(posto.size.width, posto.size.height) / 2);
    CGPathAddRoundedRect(p, NULL, gira(foto ? intera() : posto), r, r);
    if (foto) ;
    else if (!NSIsEmptyRect(lato)) CGPathAddRect(p, NULL, gira(fascia()));
    // i pallini stanno nell'angolo della sua finestra: con la barra laterale li copre gia' THE CHAT
    else if (!NSIsEmptyRect(coperti)) CGPathAddRoundedRect(p, NULL, gira(NSIntersectionRect(posto, NSOffsetRect(coperti, posto.origin.x, posto.origin.y))), 0, 0);
    [CATransaction begin];
    CATransaction.disableActions = YES;
    CAShapeLayer *m = [vista.layer.mask isKindOfClass:CAShapeLayer.class] ? (CAShapeLayer *)vista.layer.mask : [CAShapeLayer layer];
    m.frame = vista.layer.bounds;
    m.fillRule = kCAFillRuleEvenOdd;
    m.path = p;
    vista.layer.mask = m;
    if (ospite) {
        // lo stesso buco, ma pieno: qui si conta dal basso
        NSRect (^giu)(NSRect) = ^(NSRect r) { return NSMakeRect(r.origin.x, tutto.size.height - NSMaxY(r), r.size.width, r.size.height); };
        CGMutablePathRef q = CGPathCreateMutable();
        CGPathAddRoundedRect(q, NULL, giu(foto ? intera() : posto), r, r);
        if (!foto && !NSIsEmptyRect(lato)) CGPathAddRect(q, NULL, giu(fascia()));
        CAShapeLayer *s = [quadro.layer.mask isKindOfClass:CAShapeLayer.class] ? (CAShapeLayer *)quadro.layer.mask : [CAShapeLayer layer];
        s.frame = quadro.bounds;
        s.path = q;
        quadro.layer.mask = s;
        ospite.frame = giu(intera());
        CGPathRelease(q);
        quadro.hidden = NO;
    }
    [CATransaction commit];
    CGPathRelease(p);
    if (!aperto) { era_opaca = casa.opaque; era_sfondo = casa.backgroundColor; casa.opaque = NO; casa.backgroundColor = NSColor.clearColor; }
    aperto = YES;
}

static BOOL da_fuori;         // il tasto del mouse e' stato premuto fuori da THE CHAT
/// Sul riquadro il mouse e' di Discord, fuori e' di THE CHAT. Mentre si trascina non cambia padrone.
static void mouse(void) {
    // un file trascinato da un'altra app va lasciato a Discord; un trascinamento cominciato qui no
    if (!aperto || finto || (NSEvent.pressedMouseButtons && !da_fuori)) return;
    NSPoint p = NSEvent.mouseLocation;
    NSRect f = casa.frame;
    p = NSMakePoint(p.x - f.origin.x, NSMaxY(f) - p.y);
    BOOL sopra = NSPointInRect(p, foto ? intera() : posto) || NSPointInRect(p, fascia());
    if (casa.ignoresMouseEvents != sopra) casa.ignoresMouseEvents = sopra;
}

static void metti(BOOL daccapo);

static void racconta(int stato) {
    if (stato != DENTRO) chiudi_buco();
    if (stato == detto) return;
    detto = stato;
    dice(stato, minimo.width, minimo.height);
}

/// Il riquadro come lo conta AppKit, dal basso.
static NSRect dal_basso(void) { NSRect f = casa.frame, q = intera(); return NSMakeRect(f.origin.x + q.origin.x, NSMaxY(f) - NSMaxY(q), q.size.width, q.size.height); }

/// THE CHAT subito davanti a Discord, senza prendergli la tastiera; e il nero subito dietro.
static void in_fila(NSInteger n) {
    if (!n) return;
    // dalla piu' davanti: se fra le due c'e' un'altra app, e' Discord che sale, non THE CHAT che scende
    int noi = -1, lui = -1, i = 0;
    for (NSDictionary *d in CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID))) {
        NSInteger q = [d[(id)kCGWindowNumber] integerValue];
        if (fondo && q == fondo.windowNumber) continue;
        if (q == casa.windowNumber) noi = i; else if (q == n) lui = i;
        i++;
    }
    if (noi >= 0 && lui > noi + 1) {
        if (!digli(SOTTO, @(casa.windowNumber).stringValue, NO)) {
            // Discord sale quando puo': THE CHAT gli si rimette davanti anche un attimo dopo
            AXUIElementPerformAction(sua, kAXRaiseAction);
            [casa orderWindow:NSWindowAbove relativeTo:n];
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 60 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ if (sua_n == n && casa.isVisible) [casa orderWindow:NSWindowAbove relativeTo:n]; });
        }
    } else if (lui != noi + 1 || noi < 0) [casa orderWindow:NSWindowAbove relativeTo:n];
    if (!acceso || ospite) { [fondo orderOut:nil]; return; }
    if (!fondo) {
        fondo = [[NSWindow alloc] initWithContentRect:dal_basso() styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        fondo.releasedWhenClosed = NO;
        fondo.backgroundColor = NSColor.blackColor;
        fondo.hasShadow = NO;
        fondo.ignoresMouseEvents = YES;
        fondo.excludedFromWindowsMenu = YES;
        fondo.animationBehavior = NSWindowAnimationBehaviorNone;
        fondo.collectionBehavior = NSWindowCollectionBehaviorTransient | NSWindowCollectionBehaviorIgnoresCycle;
    }
    [fondo setFrame:dal_basso() display:NO];
    [fondo orderWindow:NSWindowBelow relativeTo:n];
}

/// Le finestre insieme: prima Discord, che e' un altro programma e ci mette un attimo in piu', poi THE CHAT.
static void insieme(NSPoint o) {
    static double salta;
    double ora = CFAbsoluteTimeGetCurrent();
    if (sua && ora > salta) {
        NSRect f = casa.frame, d = intera();
        CGPoint q = {o.x + d.origin.x, NSScreen.screens.firstObject.frame.size.height - (o.y + f.size.height) + d.origin.y};
        AXValueRef v = AXValueCreate(kAXValueCGPointType, &q);
        AXUIElementSetAttributeValue(sua, kAXPositionAttribute, v);
        CFRelease(v);
        // un Discord impegnato non deve frenare la mano
        double ci_mette = CFAbsoluteTimeGetCurrent() - ora;
        if (ci_mette > .03) salta = ora + ci_mette * 3;
    }
    [casa setFrameOrigin:o];
    if (fondo.visible) [fondo setFrameOrigin:dal_basso().origin];
}

/// Il tasto verde: riempie lo schermo e torna com'era. Lo schermo intero di macOS e' una scrivania a parte, e Discord non ci verrebbe.
static void riempi(void) {
    NSRect tutto = (casa.screen ?: NSScreen.mainScreen).visibleFrame;
    BOOL piena = NSEqualRects(casa.frame, tutto);
    if (!piena) piccola = casa.frame;
    else if (NSIsEmptyRect(piccola)) return;
    fretta = 5;
    [casa setFrame:piena ? piccola : tutto display:YES animate:NO];
}

@interface Verde : NSObject @end
@implementation Verde
- (void)premuto:(id)x { riempi(); }
@end
static Verde *verde;
static void prendi_verde(void) {
    NSButton *b = [casa standardWindowButton:NSWindowZoomButton];
    if (!b || b.target == verde) return;
    b.target = verde;
    b.action = @selector(premuto:);
}

static void prendi(void) {
    trascina = YES;
    presa = NSEvent.mouseLocation;
    partenza = casa.frame;
}
static void tira(void) {
    NSPoint m = NSEvent.mouseLocation;
    double su = NSMaxY((casa.screen ?: NSScreen.mainScreen).visibleFrame) - partenza.size.height;
    insieme(NSMakePoint(partenza.origin.x + m.x - presa.x, MIN(partenza.origin.y + m.y - presa.y, MAX(su, NSMinY(partenza)))));
}
static void metti(BOOL daccapo);
static void molla(void) { trascina = NO; metti(acceso); }

/// Cio' che dice l'incasso: la barra in alto di Discord e le sue scorciatoie di finestra comandano THE CHAT.
static CFDataRef sente(CFMessagePortRef da, SInt32 cosa, CFDataRef d, void *x) {
    switch (cosa) {
        case PRESA: prendi(); break;
        case MUOVI: if (trascina) tira(); break;
        case MOLLA: if (trascina) molla(); break;
        case RIEMPI: riempi(); break;
        case RIDUCI: [casa miniaturize:nil]; break;
        case CHIUDI: dispatch_async(dispatch_get_main_queue(), ^{ [casa.delegate windowShouldClose:casa]; }); break;
        case NASCONDI: [NSApp hide:nil]; break;
        case ESCI: dispatch_async(dispatch_get_main_queue(), ^{ [NSApp terminate:nil]; }); break;
        case VISORE: foto = d && CFDataGetLength(d) && CFDataGetBytePtr(d)[0] == '1'; if (aperto) metti(NO); break;
        case BOLLINO: non_letti([[NSString alloc] initWithData:(__bridge NSData *)d encoding:NSUTF8StringEncoding]); break;
    }
    return NULL;
}

/// La barra in alto: con Discord agganciato il trascinamento e' nostro, perche' quello di macOS avvisa a cose fatte.
static NSEvent *barra(NSEvent *e) {
    if (e.type == NSEventTypeLeftMouseDown) {
        NSPoint p = e.locationInWindow;
        if (e.window != casa || !sua || p.y < casa.frame.size.height - 32) return e;
        if ([[vista.window.contentView.superview hitTest:p] isKindOfClass:NSControl.class]) return e;
        if (e.clickCount == 2) { riempi(); return nil; }
        prendi();
        if (!NSApp.active) [NSApp activateIgnoringOtherApps:YES];
        [casa makeKeyAndOrderFront:nil];
        in_fila(sua_n);
        return nil;
    }
    if (!trascina) return e;
    if (e.type == NSEventTypeLeftMouseUp) molla(); else tira();
    return nil;
}

/// La copia nostra si chiude con THE CHAT. Un Discord aperto dall'utente no: quello resta suo.
static BOOL saluta(void) {
    if (!nostra || !di_chi) return NO;
    if (!digli(VIA, @"", NO)) [[NSRunningApplication runningApplicationWithProcessIdentifier:di_chi] terminate];
    salutato = di_chi;
    salutato_da = NSDate.date;
    butta_disegno();
    lascia_sua();
    di_chi = 0;
    nostra = nascosto = NO;
    prima = NSZeroRect;
    lanciato = nil;
    detto = -1;
    non_letti(@"");
    return YES;
}

static void nascondilo(BOOL si) {
    if (finto || !di_chi) return;
    NSRunningApplication *a = [NSRunningApplication runningApplicationWithProcessIdentifier:di_chi];
    if (si && !a.hidden) { nascosto = YES; [a hide]; }
    else if (!si && nascosto) { nascosto = NO; [a unhide]; }
}

/// Porta Discord sul riquadro. Anche quando si guarda altro: resta coperto da THE CHAT, e dove THE CHAT va lui segue.
static BOOL sposta(void) {
    NSRect vuole = sullo_schermo(), ha;
    if (!riquadro(sua, &ha)) return NO;
    if (!NSEqualPoints(ha.origin, vuole.origin)) { AXValueRef v = AXValueCreate(kAXValueCGPointType, &vuole.origin); AXUIElementSetAttributeValue(sua, kAXPositionAttribute, v); CFRelease(v); }
    if (!NSEqualSizes(ha.size, vuole.size)) {
        AXValueRef v = AXValueCreate(kAXValueCGSizeType, &vuole.size);
        AXUIElementSetAttributeValue(sua, kAXSizeAttribute, v);
        CFRelease(v);
        // se Discord non si stringe tanto, e' THE CHAT che si allarga
        if (acceso && riquadro(sua, &ha)) {
            CGSize serve = {ha.size.width > vuole.size.width + 1 ? ha.size.width : minimo.width, ha.size.height > vuole.size.height + 1 ? ha.size.height : minimo.height};
            if (!CGSizeEqualToSize(serve, minimo)) { minimo = serve; detto = -1; }
        }
    }
    return YES;
}

/// Lo apre senza portarlo davanti. Se era chiuso nasce nascosto: si vede solo quando e' gia' nel riquadro.
static void apri(BOOL da_chiuso) {
    NSURL *u = finto ? nil : installato();
    if (!u) return;
    lanciato = NSDate.date;
    NSWorkspaceOpenConfiguration *c = [NSWorkspaceOpenConfiguration configuration];
    c.activates = NO;
    c.hides = da_chiuso;
    c.addsToRecentItems = NO;
    if (!da_chiuso) {   // e' gia' acceso: gli si chiede solo una finestra
        NSURL *suo = [NSRunningApplication runningApplicationWithProcessIdentifier:di_chi].bundleURL;
        [NSWorkspace.sharedWorkspace openApplicationAtURL:suo ?: u configuration:c completionHandler:nil];
        return;
    }
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        NSDictionary *amb = nil;
        NSURL *vestito = col_tema(u, &amb);
        if (vestito) c.environment = amb;
        [NSWorkspace.sharedWorkspace openApplicationAtURL:vestito ?: u configuration:c completionHandler:nil];
    });
}

/// Mette Discord al suo posto. `daccapo`: guarda anche se si e' chiuso, allargato a tutto schermo o ridotto.
static void metti(BOOL daccapo) {
    if (!acceso) { if (sua) sposta(); return; }
    if (casa.isMiniaturized || trascina || riposa) return;
    if (!casa.isVisible) { [fondo orderOut:nil]; nascondilo(YES); return; }
    if (daccapo || !sua) {
        NSRunningApplication *a = in_corso();
        if (!a && !installato()) { lascia_sua(); di_chi = 0; return racconta(MANCA); }
        // prima il permesso e poi Discord: senza, si aprirebbe fuori di qui
        if (!AXIsProcessTrusted()) return racconta(PERMESSO);
        if (!a) {
            if (di_chi) { fermo = YES; butta_disegno(); non_letti(@""); }
            lascia_sua();
            di_chi = 0;
            if (finto || fermo) return racconta(SPENTO);
            // quello di prima sta ancora chiudendo: mai due insieme sugli stessi dati. Se ci ripensa, e' ancora lui
            if (salutato && !kill(salutato, 0)) { if (-salutato_da.timeIntervalSinceNow > 25) salutato = 0; return racconta(ARRIVA); }
            if (!lanciato) apri(YES);
            else if (-lanciato.timeIntervalSinceNow > 20) { lanciato = nil; fermo = YES; return racconta(SPENTO); }
            return racconta(ARRIVA);
        }
        if (a.processIdentifier != di_chi) {
            lascia_sua();
            butta_disegno();
            di_chi = a.processIdentifier;
            prima = NSZeroRect;
            BOOL copia = [a.bundleURL.path hasPrefix:casa_tema()];
            nostra = copia || getenv("THECHAT_DISCORD_INCASSO");
            dice((copia && libreria(@"libphoenix")) || getenv("THECHAT_DISCORD_VESTITO") ? VESTITO : NUDO, 0, 0);
            attese = 0;
            fretta = 15;
            muto = nostra ? NSDate.date : nil;
        }
        // la copia si e' riavviata da sola (un aggiornamento) ed e' rimasta senza incasso: la si riapre noi, una volta
        if (muto && !ripreso && -muto.timeIntervalSinceNow > 12) { ripreso = YES; saluta(); return racconta(ARRIVA); }
        lanciato = nil;
        fermo = NO;
        NSRect r;
        if (sua && !riquadro(sua, &r)) lascia_sua();
        if (!sua) sua = cerca_sua(di_chi);
        if (!sua) {
            // nascosto puo' non avere ancora una finestra; con la finestra chiusa bisogna chiedergliene una
            attese++;
            if (a.hidden && attese > 15) [a unhide];
            if (attese % 40 == 39) apri(NO);
            return racconta(ARRIVA);
        }
        attese = 0;
        // gia' agganciato, se va a schermo intero l'ha voluto l'utente (un video, una diretta): si aspetta che torni
        if (preso && vero(sua, CFSTR("AXFullScreen"))) { velo(NO); return racconta(ARRIVA); }
        if (vero(sua, CFSTR("AXFullScreen"))) { AXUIElementSetAttributeValue(sua, CFSTR("AXFullScreen"), kCFBooleanFalse); return racconta(ARRIVA); }
        if (vero(sua, kAXMinimizedAttribute)) AXUIElementSetAttributeValue(sua, kAXMinimizedAttribute, kCFBooleanFalse);
        if (NSIsEmptyRect(prima)) riquadro(sua, &prima);
        // prima di spostarla: subito dopo macOS la crede ancora dov'era
        if (!sua_n && riquadro(sua, &r)) sua_n = numero(r, a.hidden);
        prendi_disegno();
        if (a.hidden) { sposta(); nascosto = NO; fretta = 10; [a unhide]; }
    }
    NSRect ha;
    if (!sposta()) { lascia_sua(); return racconta(ARRIVA); }
    riquadro(sua, &ha);
    preso = YES;
    casa.movable = NO;
    if (daccapo || !aperto) in_fila(sua_n);
    else if (fondo.visible) [fondo setFrame:dal_basso() display:NO];
    apri_buco(pallini(ha));
    if (ospite) velo(YES);
    racconta(DENTRO);
    mouse();
}

/// THE CHAT e' tornata davanti: Discord con lei. L'ordine delle finestre macOS lo aggiorna un attimo dopo, e si riguarda.
static void davanti(void) {
    riposa = NO;
    nascondilo(NO);
    metti(acceso);
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 60 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ if (acceso && aperto && !trascina && casa.isVisible) in_fila(sua_n); });
}

/// Una volta. `f` e' la NSView della finestra; `prova` il finto Discord, o 0.
void discord_parti(Dice d, void *f, int prova) {
    dice = d;
    vista = (__bridge NSView *)f;
    casa = vista.window;
    finto = prova;
    verde = [Verde new];
    casa.collectionBehavior = (casa.collectionBehavior & ~NSWindowCollectionBehaviorFullScreenPrimary) | NSWindowCollectionBehaviorFullScreenNone;
    prendi_verde();
    tasti = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown | NSEventMaskLeftMouseDragged | NSEventMaskLeftMouseUp handler:^NSEvent *(NSEvent *e) { return barra(e); }];
    CFMessagePortRef qui = CFMessagePortCreateLocal(NULL, (__bridge CFStringRef)[NSString stringWithFormat:@"it.thechat.mac.discord.casa.%d", getpid()], sente, NULL, NULL);
    if (qui) CFRunLoopAddSource(CFRunLoopGetMain(), CFMessagePortCreateRunLoopSource(NULL, qui, 0), kCFRunLoopCommonModes);
    NSNotificationCenter *c = NSNotificationCenter.defaultCenter, *s = NSWorkspace.sharedWorkspace.notificationCenter;
    void (^segui)(NSNotification *) = ^(NSNotification *n) { prendi_verde(); if (!trascina) metti(NO); };
    void (^torna)(NSNotification *) = ^(NSNotification *n) { davanti(); };
    void (^via)(NSNotification *) = ^(NSNotification *n) { [fondo orderOut:nil]; if (sua) nascondilo(YES); };
    for (NSNotificationName n in @[NSWindowDidMoveNotification, NSWindowDidResizeNotification, NSWindowDidEndLiveResizeNotification]) [c addObserverForName:n object:casa queue:nil usingBlock:segui];
    for (NSNotificationName n in @[NSWindowDidDeminiaturizeNotification, NSWindowDidBecomeKeyNotification]) [c addObserverForName:n object:casa queue:nil usingBlock:torna];
    [c addObserverForName:NSApplicationDidUnhideNotification object:nil queue:nil usingBlock:torna];
    // ridotta o nascosta THE CHAT, Discord non resta da solo in mezzo allo schermo
    [c addObserverForName:NSWindowWillMiniaturizeNotification object:casa queue:nil usingBlock:via];
    [c addObserverForName:NSApplicationDidHideNotification object:nil queue:nil usingBlock:via];
    [s addObserverForName:NSWorkspaceDidActivateApplicationNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n) {
        NSRunningApplication *a = n.userInfo[NSWorkspaceApplicationKey];
        if (!di_chi || a.processIdentifier != di_chi) return;
        if (acceso) metti(YES);
        else if (!finto && sua && casa.isVisible && !casa.isMiniaturized && !casa.attachedSheet) dice(GUARDALO, 0, 0);
    }];
}

/// Il giro di controllo: svelto finche' Discord non e' al suo posto, poi una volta al secondo.
static void gira(void) {
    if (!acceso) return;
    BOOL svelto = detto == ARRIVA || detto == PERMESSO || fretta > 0;
    if (fretta > 0) fretta--;
    ronda = [NSTimer scheduledTimerWithTimeInterval:svelto ? .2 : 1 repeats:NO block:^(NSTimer *t) { metti(YES); gira(); }];
    ronda.tolerance = svelto ? .05 : .3;
}

/// Dov'e' il riquadro, e se si guarda Discord.
void discord_posto(bool si, double x, double y, double largo, double alto, double angolo) {
    posto = NSMakeRect(x, y, largo, alto);
    raggio = angolo;
    BOOL era = acceso;
    acceso = si && largo > 50 && alto > 50;
    if (acceso && !era) {
        riposa = NO;
        detto = -1;
        [ronda invalidate];
        gira();
        NSEventMask m = NSEventMaskMouseMoved | NSEventMaskLeftMouseUp | NSEventMaskRightMouseUp | NSEventMaskLeftMouseDown | NSEventMaskLeftMouseDragged;
        // il mouse sulle altre app non chiede permessi: la tastiera li chiederebbe, e qui non serve
        if (!finto) ascolti = @[[NSEvent addGlobalMonitorForEventsMatchingMask:m handler:^(NSEvent *e) { if (e.type == NSEventTypeLeftMouseDown) da_fuori = !NSPointInRect(NSEvent.mouseLocation, casa.frame); mouse(); }], [NSEvent addLocalMonitorForEventsMatchingMask:m handler:^NSEvent *(NSEvent *e) { if (e.type == NSEventTypeLeftMouseDown) da_fuori = NO; mouse(); return e; }]];
    }
    if (!acceso && era) {
        [ronda invalidate];
        ronda = nil;
        for (id a in ascolti) [NSEvent removeMonitor:a];
        ascolti = nil;
        // resta dov'e', coperto: tornarci e' immediato, e una chiamata continua
        chiudi_buco();
    }
    metti(acceso && !era);
}

/// Dov'e' il pezzo di barra laterale per i suoi server e canali. Vale dal prossimo `discord_posto`, che arriva subito dopo.
void discord_lato(bool si, double x, double y, double largo, double alto) { lato = si && largo > 50 && alto > 50 ? NSMakeRect(x, y, largo, alto) : NSZeroRect; }

/// I tasti del riquadro: 0 apre Discord, 1 chiede il permesso di spostarne la finestra.
void discord_fai(int cosa) {
    if (finto) return;
    if (cosa == 1) {
        // la prima volta macOS aggiunge THE CHAT all'elenco e lo dice lui; dopo si apre direttamente l'elenco
        static BOOL chiesto;
        if (!chiesto) AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)@{(__bridge id)kAXTrustedCheckOptionPrompt: @YES});
        else [NSWorkspace.sharedWorkspace openURL:[NSURL URLWithString:@"x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"]];
        chiesto = YES;
        return;
    }
    fermo = NO;
    apri(YES);
    racconta(ARRIVA);
}

/// La finestra si chiude ma THE CHAT resta nella barra dei menu: la copia di Discord si chiude, e riaprendo la finestra torna.
void discord_riposa(void) { riposa = YES; chiudi_buco(); saluta(); }

/// THE CHAT si chiude: la copia nostra con lei; un Discord aperto dall'utente torna com'era, e resta acceso.
void discord_lascia(void) {
    acceso = NO;
    chiudi_buco();
    if (saluta()) return;
    nascondilo(NO);
    if (!sua || NSIsEmptyRect(prima)) return;
    AXValueRef p = AXValueCreate(kAXValueCGPointType, &prima.origin), q = AXValueCreate(kAXValueCGSizeType, &prima.size);
    AXUIElementSetAttributeValue(sua, kAXPositionAttribute, p);
    AXUIElementSetAttributeValue(sua, kAXSizeAttribute, q);
    CFRelease(p);
    CFRelease(q);
    // la finestra che sparisce fa ancora qualche passo: non deve riprenderselo
    lascia_sua();
    di_chi = 0;
}

/// Per le prove: un trascinamento di `passi` passi, e quanto si scostano le due finestre mentre si va; con 0 il tasto verde, con -1 THE CHAT davanti.
char *discord_muovi(int passi, double dx, double dy) {
    if (!passi) { riempi(); return strdup("riempi"); }
    if (passi < 0) { [casa orderFrontRegardless]; davanti(); return strdup("davanti"); }   // come un clic su THE CHAT
    NSPoint da = casa.frame.origin;
    double peggio = 0, tempo = 0, lungo = 0;
    trascina = YES;
    for (int i = 1; i <= passi; i++) {
        double t = CFAbsoluteTimeGetCurrent();
        insieme(NSMakePoint(da.x + dx * i / passi, da.y + dy * i / passi));
        t = CFAbsoluteTimeGetCurrent() - t;
        tempo += t;
        lungo = MAX(lungo, t);
        NSRect ha = NSZeroRect, vuole = sullo_schermo();
        riquadro(sua, &ha);
        peggio = MAX(peggio, MAX(fabs(ha.origin.x - vuole.origin.x), fabs(ha.origin.y - vuole.origin.y)));
        usleep(8000);
    }
    trascina = NO;
    metti(acceso);
    return strdup([NSString stringWithFormat:@"scarto=%.1f medio=%.2fms peggiore=%.2fms", peggio, tempo / passi * 1000, lungo * 1000].UTF8String);
}

/// Per le prove: buco, chi sta davanti, dove sono le due finestre.
char *discord_come(void) {
    NSRect ha = NSZeroRect, vuole = sullo_schermo();
    if (sua) riquadro(sua, &ha);
    NSInteger n = sua_n;
    NSArray *l = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID));   // dalla piu' davanti
    int noi = -1, lui = -1, i = 0;
    for (NSDictionary *d in l) { NSInteger q = [d[(id)kCGWindowNumber] integerValue]; if (q == casa.windowNumber) noi = i; if (n && q == n) lui = i; i++; }
    return strdup([NSString stringWithFormat:@"stato=%d buco=%d foto=%d attaccata=%d davanti=%d scarto=%.0f,%.0f,%.0f,%.0f opaca=%d dentro=%d velata=%d finestra=%ld", detto, aperto, foto, noi >= 0 && lui == noi + 1, noi >= 0 && lui >= 0 && noi < lui, ha.origin.x - vuole.origin.x, ha.origin.y - vuole.origin.y, ha.size.width - vuole.size.width, ha.size.height - vuole.size.height, casa.opaque, ospite && !quadro.hidden, velata, (long)casa.windowNumber].UTF8String);
}
