// Génère toutes les icônes de l'app à partir de la source officielle `icone.png` (2048×2048).
// Usage (macOS, depuis la racine du projet) :  swift scripts/build-icons.swift
//
// Sorties (dans public/) :
//   favicon.ico                 16 + 32 + 48 (PNG intégrés)  → onglet, /favicon.ico
//   favicon-16.png, favicon-32.png                           → onglet (écrans standard et Retina)
//   apple-touch-icon.png        180                          → iOS / iPadOS
//   icon-192.png … icon-1024.png  purpose "any"              → PWA Android / Windows / macOS / ChromeOS
//   icon-maskable-192.png, icon-maskable-512.png             → PWA Android (icône adaptative)
//   logo.png                    1024                         → image de partage (og:image)
//
// Les réductions utilisent un filtre Lanczos (Core Image) pour garder un rendu net en haute densité.

import AppKit
import CoreImage
import Foundation

let root = FileManager.default.currentDirectoryPath
let sourceURL = URL(fileURLWithPath: root + "/icone.png")
let outDir = root + "/public/"

guard let srcImage = CIImage(contentsOf: sourceURL) else {
    fputs("Impossible de lire \(sourceURL.path)\n", stderr)
    exit(1)
}
let srcSize = srcImage.extent.size
guard srcSize.width == srcSize.height else {
    fputs("icone.png doit être carrée (actuellement \(srcSize.width)×\(srcSize.height))\n", stderr)
    exit(1)
}

let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
let ciContext = CIContext(options: [.workingColorSpace: srgb, .outputColorSpace: srgb])

/// Redimensionne la source en carré `size`×`size` avec un filtre Lanczos.
func resized(_ size: Int) -> CGImage {
    let scale = CGFloat(size) / srcSize.width
    let f = CIFilter(name: "CILanczosScaleTransform")!
    f.setValue(srcImage, forKey: kCIInputImageKey)
    f.setValue(scale, forKey: kCIInputScaleKey)
    f.setValue(1.0, forKey: kCIInputAspectRatioKey)
    let out = f.outputImage!.cropped(to: CGRect(x: 0, y: 0, width: size, height: size))
    return ciContext.createCGImage(out, from: CGRect(x: 0, y: 0, width: size, height: size), format: .RGBA8, colorSpace: srgb)!
}

func pngData(_ img: CGImage) -> Data {
    let rep = NSBitmapImageRep(cgImage: img)
    return rep.representation(using: .png, properties: [:])!
}

func write(_ data: Data, _ name: String) {
    try! data.write(to: URL(fileURLWithPath: outDir + name))
    print("  \(name)  (\(data.count / 1024) Ko)")
}

func makeContext(_ size: Int) -> CGContext {
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                        space: srgb, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.interpolationQuality = .high
    return ctx
}

func color(_ hex: UInt32) -> CGColor {
    CGColor(colorSpace: srgb, components: [CGFloat((hex >> 16) & 0xFF) / 255, CGFloat((hex >> 8) & 0xFF) / 255,
                                            CGFloat(hex & 0xFF) / 255, 1])!
}

/// Icône maskable : le logo est réduit à 80 % (zone de sécurité du standard W3C),
/// le fond dégradé de la source est prolongé jusqu'aux bords, et les courbes
/// s'estompent sur les côtés pour éviter tout cadre visible une fois l'icône rognée.
func maskable(_ size: Int) -> CGImage {
    let inner = Int((Double(size) * 0.80).rounded())
    let inset = CGFloat(size - inner) / 2
    let ctx = makeContext(size)

    // Fond : mêmes couleurs que la source (haut #FFFEFF, milieu #F8F9FB, bas #EDF0F5),
    // calées pour que le dégradé coïncide exactement avec celui du logo réduit.
    let s = CGFloat(size)
    let top = inset / s, bottom = 1 - inset / s
    let grad = CGGradient(colorsSpace: srgb,
                          colors: [color(0xFFFEFF), color(0xFFFEFF), color(0xF8F9FB), color(0xEDF0F5), color(0xEDF0F5)] as CFArray,
                          locations: [0, top, 0.5, bottom, 1])!
    // Core Graphics a l'origine en bas : on dessine du haut (y = s) vers le bas (y = 0).
    ctx.drawLinearGradient(grad, start: CGPoint(x: 0, y: s), end: CGPoint(x: 0, y: 0), options: [])

    // Masque alpha : fondu horizontal sur les bords gauche et droit du logo.
    let feather = CGFloat(inner) * 0.06
    let maskCtx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                            space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)!
    let gray = CGColorSpaceCreateDeviceGray()
    let fade = CGGradient(colorsSpace: gray,
                          colors: [CGColor(gray: 0, alpha: 1), CGColor(gray: 1, alpha: 1),
                                   CGColor(gray: 1, alpha: 1), CGColor(gray: 0, alpha: 1)] as CFArray,
                          locations: [0, feather / CGFloat(inner), 1 - feather / CGFloat(inner), 1])!
    maskCtx.setFillColor(gray: 0, alpha: 1)
    maskCtx.fill(CGRect(x: 0, y: 0, width: size, height: size))
    maskCtx.clip(to: CGRect(x: inset, y: inset, width: CGFloat(inner), height: CGFloat(inner)))
    maskCtx.drawLinearGradient(fade, start: CGPoint(x: inset, y: 0), end: CGPoint(x: inset + CGFloat(inner), y: 0), options: [])
    let mask = maskCtx.makeImage()!

    ctx.saveGState()
    ctx.clip(to: CGRect(x: 0, y: 0, width: size, height: size), mask: mask)
    ctx.draw(resized(inner), in: CGRect(x: inset, y: inset, width: CGFloat(inner), height: CGFloat(inner)))
    ctx.restoreGState()
    return ctx.makeImage()!
}

/// Fichier .ico contenant des images PNG (format accepté par tous les navigateurs actuels et Windows Vista+).
func ico(_ sizes: [Int]) -> Data {
    let pngs = sizes.map { pngData(resized($0)) }
    var d = Data()
    func u16(_ v: Int) { var x = UInt16(v).littleEndian; d.append(Data(bytes: &x, count: 2)) }
    func u32(_ v: Int) { var x = UInt32(v).littleEndian; d.append(Data(bytes: &x, count: 4)) }
    u16(0); u16(1); u16(sizes.count)
    var offset = 6 + 16 * sizes.count
    for (i, s) in sizes.enumerated() {
        d.append(UInt8(s >= 256 ? 0 : s)); d.append(UInt8(s >= 256 ? 0 : s))
        d.append(0); d.append(0)   // palette, réservé
        u16(1); u16(32)            // plans, bits par pixel
        u32(pngs[i].count); u32(offset)
        offset += pngs[i].count
    }
    pngs.forEach { d.append($0) }
    return d
}

print("Icônes générées depuis icone.png (\(Int(srcSize.width))×\(Int(srcSize.height))) :")
write(ico([16, 32, 48]), "favicon.ico")
write(pngData(resized(16)), "favicon-16.png")
write(pngData(resized(32)), "favicon-32.png")
write(pngData(resized(180)), "apple-touch-icon.png")
for s in [192, 256, 384, 512, 1024] { write(pngData(resized(s)), "icon-\(s).png") }
for s in [192, 512] { write(pngData(maskable(s)), "icon-maskable-\(s).png") }
write(pngData(resized(1024)), "logo.png")
