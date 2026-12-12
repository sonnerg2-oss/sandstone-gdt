/** Optional Tailwind CSS preset synced with design/sandstone-tokens.json */
export default {
  theme: {
    extend: {
      colors: {
        sandstone: {
          canvas: "#F6F3EC", card: "#FCFBF8",
          subtle: "#EFEAE0", inset: "#F3EFE6",
          border: "#E4DDD0", strong: "#CFC5B4",
          bronze: "#9A7B56", bronzeDark: "#755B3E",
          bronzeLight: "#D8C7AF", bronzeSoft: "#E7DCCB",
        },
        ink: { primary: "#1F1D1A", secondary: "#5C564C", tertiary: "#8A8275" },
        signal: { sage: "#4E6E58", sageSoft: "#E4ECE6", slate: "#4A6572", terracotta: "#A85545", terracottaSoft: "#F3E5E2" },
      },
      fontFamily: { sans: ["Inter", "-apple-system", "sans-serif"], mono: ["JetBrains Mono", "monospace"] },
      borderRadius: { card: "12px", control: "8px", pill: "999px" },
    },
  },
};
