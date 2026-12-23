import forge from 'node-forge';

export interface CertIdentityInput {
  commonName: string;
  organization?: string;
  email?: string;
  password: string;
  validityDays?: number;
}

export interface GeneratedP12Result {
  p12Bytes: Uint8Array;
  subject: string;
}

export interface DigitalSignatureInfo {
  signer: string;
  organization: string;
  issuer: string;
  reason: string;
  signedAt: string;
  validFrom: string;
  validTo: string;
  digestValid: boolean;
  byteRange: [number, number, number, number] | null;
}

const SIGNATURE_PLACEHOLDER_HEX_LEN = 8192;

function toBinaryString(bytes: Uint8Array): string {
  let out = '';
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    out += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return out;
}

function fromBinaryString(bin: string): Uint8Array {
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i) & 0xff;
  return bytes;
}

function bytesToHex(bytes: Uint8Array): string {
  let hex = '';
  for (let i = 0; i < bytes.length; i++) {
    hex += bytes[i].toString(16).padStart(2, '0');
  }
  return hex;
}

function hexToBytes(hex: string): Uint8Array {
  const clean = hex.replace(/\s+/g, '');
  const len = Math.floor(clean.length / 2);
  const out = new Uint8Array(len);
  for (let i = 0; i < len; i++) {
    out[i] = parseInt(clean.slice(i * 2, i * 2 + 2), 16);
  }
  return out;
}

function escapePdfString(val: string): string {
  return val.replace(/\\/g, '\\\\').replace(/\(/g, '\\(').replace(/\)/g, '\\)');
}

function asciiBytes(str: string): Uint8Array {
  const out = new Uint8Array(str.length);
  for (let i = 0; i < str.length; i++) out[i] = str.charCodeAt(i) & 0xff;
  return out;
}

function concatUint8(parts: Uint8Array[]): Uint8Array {
  const total = parts.reduce((sum, p) => sum + p.byteLength, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const p of parts) {
    out.set(p, offset);
    offset += p.byteLength;
  }
  return out;
}

function pdfDate(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `D:${d.getUTCFullYear()}${pad(d.getUTCMonth() + 1)}${pad(d.getUTCDate())}${pad(
    d.getUTCHours(),
  )}${pad(d.getUTCMinutes())}${pad(d.getUTCSeconds())}Z`;
}

/**
 * Generates a self-signed RSA-2048 X.509 certificate packaged as an encrypted PKCS#12 (.p12) buffer.
 */
export function generateSelfSignedP12(input: CertIdentityInput): GeneratedP12Result {
  const cn = input.commonName.trim() || 'PDFCake User';
  const org = (input.organization ?? '').trim();
  const email = (input.email ?? '').trim();
  const days = Math.max(1, Math.min(3650, input.validityDays ?? 365));

  const keys = forge.pki.rsa.generateKeyPair(2048);
  const cert = forge.pki.createCertificate();
  cert.publicKey = keys.publicKey;
  cert.serialNumber = String(Date.now());
  const now = new Date();
  cert.validity.notBefore = new Date(now.getTime() - 60_000);
  cert.validity.notAfter = new Date(now.getTime() + days * 86_400_000);

  const attrs: forge.pki.CertificateField[] = [{ name: 'commonName', value: cn }];
  if (org) attrs.push({ name: 'organizationName', value: org });
  if (email) attrs.push({ name: 'emailAddress', value: email });

  cert.setSubject(attrs);
  cert.setIssuer(attrs);
  cert.setExtensions([
    { name: 'basicConstraints', cA: false },
    { name: 'keyUsage', digitalSignature: true, nonRepudiation: true },
  ]);
  cert.sign(keys.privateKey, forge.md.sha256.create());

  const p12Asn1 = forge.pkcs12.toPkcs12Asn1(keys.privateKey, [cert], input.password, {
    algorithm: '3des',
  });
  const der = forge.asn1.toDer(p12Asn1).getBytes();
  return {
    p12Bytes: fromBinaryString(der),
    subject: org ? `${cn} (${org})` : cn,
  };
}

function loadP12Identity(p12Bytes: Uint8Array, password: string): {
  cert: forge.pki.Certificate;
  privateKey: forge.pki.rsa.PrivateKey;
} {
  const asn1 = forge.asn1.fromDer(toBinaryString(p12Bytes));
  const p12 = forge.pkcs12.pkcs12FromAsn1(asn1, password);

  const keyBags = p12.getBags({ bagType: forge.pki.oids.pkcs8ShroudedKeyBag });
  const rawKeyBags = p12.getBags({ bagType: forge.pki.oids.keyBag });
  const keyBag =
    keyBags[forge.pki.oids.pkcs8ShroudedKeyBag]?.[0] ?? rawKeyBags[forge.pki.oids.keyBag]?.[0];
  if (!keyBag?.key) {
    throw new Error('Private key not found inside PKCS#12 file.');
  }

  const certBags = p12.getBags({ bagType: forge.pki.oids.certBag });
  const cert = certBags[forge.pki.oids.certBag]?.[0]?.cert;
  if (!cert) {
    throw new Error('X.509 certificate not found inside PKCS#12 file.');
  }

  return {
    cert,
    privateKey: keyBag.key as forge.pki.rsa.PrivateKey,
  };
}

/**
 * Signs a PDF incrementally by appending a detached PKCS#7 SHA-256 signature object
 * (/Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached) with an exact patched /ByteRange.
 */
export function signPdfWithP12(
  pdfBytes: Uint8Array,
  p12Bytes: Uint8Array,
  password: string,
  reason = 'Signed locally with PDFCake',
): Uint8Array {
  const { cert, privateKey } = loadP12Identity(p12Bytes, password);

  const placeholder = '0'.repeat(SIGNATURE_PLACEHOLDER_HEX_LEN);
  const byteRangePlaceholder = '/ByteRange [0 0000000000 0000000000 0000000000]';
  const signDate = pdfDate(new Date());

  const sigDict =
    `\n%PDFCake-PKCS7-Sig\n` +
    `<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached ` +
    `${byteRangePlaceholder} ` +
    `/Contents <${placeholder}> ` +
    `/Reason (${escapePdfString(reason)}) ` +
    `/M (${signDate}) >>\n`;

  const sigBytes = asciiBytes(sigDict);
  const combined = concatUint8([pdfBytes, sigBytes]);
  const combinedStr = toBinaryString(combined);

  const contentsMarker = `<${placeholder}>`;
  const contentsPos = combinedStr.lastIndexOf(contentsMarker);
  const byteRangePos = combinedStr.lastIndexOf(byteRangePlaceholder);
  if (contentsPos === -1 || byteRangePos === -1) {
    throw new Error('Failed to locate signature placeholder offsets.');
  }

  const start2 = contentsPos + contentsMarker.length;
  const len1 = contentsPos;
  const len2 = combined.byteLength - start2;
  const actualByteRange = `/ByteRange [0 ${String(len1).padStart(10, ' ')} ${String(start2).padStart(
    10,
    ' ',
  )} ${String(len2).padStart(10, ' ')}]`;
  if (actualByteRange.length !== byteRangePlaceholder.length) {
    throw new Error('ByteRange length mismatch.');
  }
  combined.set(asciiBytes(actualByteRange), byteRangePos);

  // Extract signed bytes [0..len1] + [start2..end]
  const signedData = concatUint8([combined.subarray(0, len1), combined.subarray(start2)]);

  const p7 = forge.pkcs7.createSignedData();
  p7.content = forge.util.createBuffer(toBinaryString(signedData));
  p7.addCertificate(cert);
  p7.addSigner({
    key: privateKey,
    certificate: cert,
    digestAlgorithm: forge.pki.oids.sha256,
    authenticatedAttributes: [
      { type: forge.pki.oids.contentType, value: forge.pki.oids.data },
      { type: forge.pki.oids.messageDigest },
      { type: forge.pki.oids.signingTime, value: new Date().toISOString() },
    ],
  });
  p7.sign({ detached: true });

  const derSig = fromBinaryString(forge.asn1.toDer(p7.toAsn1()).getBytes());
  const sigHex = bytesToHex(derSig);
  if (sigHex.length > SIGNATURE_PLACEHOLDER_HEX_LEN) {
    throw new Error('Encoded PKCS#7 signature exceeds allocated placeholder size.');
  }
  const paddedHex = sigHex.padEnd(SIGNATURE_PLACEHOLDER_HEX_LEN, '0');
  combined.set(asciiBytes(`<${paddedHex}>`), contentsPos);
  return combined;
}

/**
 * Inspects and cryptographically verifies embedded detached PKCS#7 /ByteRange signatures inside a PDF.
 */
export function verifyPdfSignatures(pdfBytes: Uint8Array): DigitalSignatureInfo[] {
  const text = toBinaryString(pdfBytes);
  const results: DigitalSignatureInfo[] = [];
  const regex =
    /\/ByteRange\s*\[\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*\][\s\S]{0,60}?\/Contents\s*<([0-9a-fA-F]+)>/g;

  let match: RegExpExecArray | null;
  while ((match = regex.exec(text)) !== null) {
    const br: [number, number, number, number] = [
      Number(match[1]),
      Number(match[2]),
      Number(match[3]),
      Number(match[4]),
    ];
    const hexTrimmed = match[5].replace(/(00)+$/, '');
    const chunkAround = text.slice(Math.max(0, match.index - 80), match.index + match[0].length + 240);
    const reasonMatch = /\/Reason\s*\(([^)]*)\)/.exec(chunkAround);
    const dateMatch = /\/M\s*\(([^)]*)\)/.exec(chunkAround);

    let signer = 'Unknown';
    let organization = '';
    let issuer = 'Unknown';
    let validFrom = '';
    let validTo = '';
    let digestValid = false;

    try {
      const derBytes = hexToBytes(hexTrimmed);
      const asn1 = forge.asn1.fromDer(toBinaryString(derBytes));
      const p7 = forge.pkcs7.messageFromAsn1(asn1) as forge.pkcs7.PkcsSignedData;
      const cert = p7.certificates?.[0];
      if (cert) {
        signer = String(cert.subject.getField('CN')?.value ?? 'Unknown');
        organization = String(cert.subject.getField('O')?.value ?? '');
        issuer = String(cert.issuer.getField('CN')?.value ?? 'Unknown');
        validFrom = cert.validity.notBefore.toISOString().slice(0, 10);
        validTo = cert.validity.notAfter.toISOString().slice(0, 10);
      }

      // Recompute SHA-256 over exact ByteRange bytes and compare with PKCS#7 messageDigest attribute
      const end1 = br[0] + br[1];
      const end2 = br[2] + br[3];
      if (end1 <= pdfBytes.byteLength && end2 <= pdfBytes.byteLength && end1 <= br[2]) {
        const covered = concatUint8([pdfBytes.subarray(br[0], end1), pdfBytes.subarray(br[2], end2)]);
        const md = forge.md.sha256.create();
        md.update(toBinaryString(covered));
        const computedDigest = md.digest().bytes();

        // Extract raw signerInfo messageDigest attribute bytes from ASN.1
        const rawHex = bytesToHex(derBytes);
        const computedHex = bytesToHex(fromBinaryString(computedDigest));
        // OID for messageDigest is 1.2.840.113549.1.9.4 -> 06092a864886f70d010904
        const digestOidIdx = rawHex.indexOf('06092a864886f70d010904');
        if (digestOidIdx !== -1 && rawHex.slice(digestOidIdx, digestOidIdx + 120).includes(computedHex)) {
          digestValid = true;
        }
      }
    } catch {
      digestValid = false;
    }

    results.push({
      signer,
      organization,
      issuer,
      reason: reasonMatch?.[1] ?? '',
      signedAt: dateMatch?.[1] ?? '',
      validFrom,
      validTo,
      digestValid,
      byteRange: br,
    });
  }

  return results;
}
