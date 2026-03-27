pub struct GameData<'a> {
    pub title: &'a str,
    pub keywords: &'a [&'a str],
    pub description: &'a str,
    pub image_url: &'a str,
    pub release_date: &'a str,
}

pub const GAMES: &[GameData]=&[
    GameData{
        title:"Tekken",
        keywords:&["1","tekken 1","original","t1"],
        description:"Tekken (鉄拳? lit. Iron Fist), also known retrospectively as Tekken 1, is a fighting game and the first entry in the Tekken series. It was first released in 1994 in arcades and was soon ported to the PlayStation home console; in later years it was included in Tekken 5's Arcade History mode, in 2005 it was included in NamCollection, and in 2011 it was released for the PlayStation 3, PlayStation Portable and PlayStation Vita via the Playstation Network. Tekken was developed and published by Namco as one of the earliest fully 3D fighting games, coming a year after rival Sega's Virtua Fighter. Tekken was succeeded a year later by a sequel, Tekken 2.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/9/9d/Tekken_1_PS1_Cover.png/revision/latest?cb=20240319181207&path-prefix=en",
        release_date:"December 9, 1994",
    },
    GameData{
        title:"Tekken 2",
        keywords:&["2","t2"],
        description:"Tekken 2 (鉄拳2 Tekken Tsū?, lit. Iron Fist 2) is the second installment in the Tekken fighting game series. The game was first released in arcades in 1995, and later released for the PlayStation in 1996. It was included in the Arcade History mode of Tekken 5, released in 2005 for the PlayStation 2, and was later released in 2007 for the PlayStation 3 and PlayStation Portable via the PlayStation Network. Mobile phone versions were also developed and released in 2006 and 2008, as well as a version for the Zeebo in 2009. Tekken 2 made various improvements over its predecessor in terms of graphics and features, and the PlayStation port included several new game modes. It became one of the best-selling games of the early PlayStation era, later eclipsed by its successor Tekken 3.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/4/45/Tekken_2-game-cover.jpg/revision/latest?cb=20230524113818&path-prefix=en",
        release_date:"August 3, 1995",
    },
    GameData{
        title:"Tekken 3",
        keywords:&["3","t3"],
        description:"Tekken 3 (鉄拳3 Tekken Suri?, lit. Iron Fist 3) is the third installment in the Tekken fighting game series. It was originally released in 1997 in arcades, with a home release for the PlayStation following in 1998. A simplified \"arcade\" version of the game was released in 2005 for the PlayStation 2 as part of the Arcade History mode featured exclusively in Tekken 5. Tekken 3 was the first game released on Namco System 12 hardware (an improvement over Tekken and Tekken 2, which used System 11). The game had a significant high energy gameplay and feel, which contributed to it being often considered the best game in the entire series by both fans and critics and one of the greatest games of its genre on the original PlayStation. It was the last installment in the Tekken series to be released for the original PlayStation; it was followed by the spin-off Tekken Tag Tournament and its successor Tekken 4 exclusively on PlayStation 2.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/a/aa/Tekken_3_Boxart.jpg/revision/latest/scale-to-width-down/1000?cb=20140130214144&path-prefix=en",
        release_date:"March 20, 1997",
    },
    GameData{
        title:"Tekken 4",
        keywords:&["4","t4"],
        description:"Tekken 4 (鉄拳4 Tekken Fō?, lit. Iron Fist 4) is the fourth main installment in the Tekken video game franchise, and the second game in the series (first in the main series) released for the PlayStation 2. Developed and published by Namco, it was released as an arcade game in 2001 and on the PlayStation 2 in 2002, with the tagline A New Century of Fighting. The game introduced significantly altered gameplay and mechanics compared to its predecessors; these experimental changes divided opinion amongst fans and critics. It was, however, praised for highly realistic graphics and visuals for its time, as well as its cinematic endings. Tekken 4 is notably the first canon game where the three major series protagonists, Heihachi Mishima, Kazuya Mishima, and Jin Kazama, appear together. It was followed by Tekken 5 and the standalone update to Tekken 5; Tekken 5: Dark Resurrection.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/8/84/Tekken4boxart.jpg/revision/latest/scale-to-width-down/1000?cb=20111002150325&path-prefix=en",
        release_date:"August 2001",
    },
    GameData{
        title:"Tekken 5",
        keywords:&["5","t5"],
        description:"Tekken 5 (鉄拳5 Tekken Faibu?, lit. Iron Fist 5) is the fifth main installment in the Tekken series of fighting games, first released on arcades on November 15, 2004 and ported to the PlayStation 2 home console on February 24, 2005. It was followed by an update, Tekken 5: Dark Resurrection. The gameplay of Tekken 5 is akin to the formula previously seen in Tekken 3, while it takes certain features that were introduced in Tekken 4. The game was released during the 10th anniversary of the series, and so the PlayStation 2 port came with an Arcade History mode where the arcade versions of the original trilogy are emulated and playable. The home version of Tekken 5 also came with new character customization options and a mini-game called Devil Within. It was followed by Tekken 6 on PlayStation 3.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/e/e5/Tekken-5-playstation-2-front-cover.jpg/revision/latest?cb=20190821092214&path-prefix=en",
        release_date:"November 15, 2004",
    },
    GameData{
        title:"Tekken 6",
        keywords:&["6","t6"],
        description:"Tekken 6 (鉄拳6 Tekken Shikkusu?, lit. Iron Fist 6) is a fighting game developed and published by Namco. It is the sixth main installment in the Tekken franchise and the first multi-platform title. It was released in Japanese arcades on November 26, 2007 as the first game running on the PlayStation 3-based System 357 arcade board. The game received an update, subtitled Bloodline Rebellion, a year later. A home version based on the update was released for PlayStation 3, Xbox 360 and PlayStation Portable in late 2009. Compared to Tekken 5, notable changes in Tekken 6 were improved physics, the new Bound and Rage systems, and the Scenario Campaign mode (on PS3 and Xbox 360 only). It was followed by the spin-off game Tekken Tag Tournament 2 for Japanese arcades in 2011, and PlayStation 3, Xbox 360, and Wii U in 2012. It was also followed canonically by Tekken 7, released in Japanese",
        image_url:"https://static.wikia.nocookie.net/tekken/images/e/e4/Tekken6_Box_Front_PS3.jpg/revision/latest/scale-to-width-down/1000?cb=20120811144656&path-prefix=en",
        release_date:"November 26, 2007",
    },
    GameData{
        title:"Tekken 7",
        keywords:&["7","t7"],
        description:"Tekken 7 (鉄拳7 Tekken Sebun?, lit. Iron Fist 7) is the seventh main installment in the Tekken series, developed and published by Bandai Namco Entertainment. The game runs on Unreal Engine 4, making it the first game of the series to run on this engine.[1] An update of the arcade version was released called Tekken 7: Fated Retribution. The console version is based on said update. Since its first release, the game has subsequently been released in several editions with access to different downloadable content. It was followed by Tekken 8 on the PlayStation 5, Xbox Series X, and personal computers.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/3/32/Tekken_7_Xbox_One_Promo_Art.jpeg/revision/latest/scale-to-width-down/1000?cb=20210611140006&path-prefix=en",
        release_date:"March 18, 2015",
    },
    GameData{
        title:"Tekken 8",
        keywords:&["8","t8"],
        description:"Tekken 8 (鉄拳8) is the eighth main installment in the Tekken series. It is a fighting game developed by Bandai Namco Studios and Arika and published by Bandai Namco Entertainment. It was announced on September 13th, 2022 via the PlayStation State of Play. The game was released on January 26, 2024 for PlayStation 5, Xbox Series X/S, and PC via Steam. Prior to the game's release, Katsuhiro Harada revealed, \"This new entry will focus on the father and son showdown between Kazuya Mishima and Jin Kazama.\" Harada stated that Tekken 8 is set six months after Tekken 7 and will feature Jun Kazama as a \"focal point of the story.\" In a press release, Bandai Namco Entertainment stated the following: \"This latest saga begins where the previous title left off, with a world mired deep in the devastating war between Kazuya Mishima and Jin Kazama. After suffering what seems to be a defeat from Kazuya, Jin faces his own fate. His mother, Jun Kazama, appears after her absence from the Tekken franchise to try and turn the tide in this blood feud.\"",
        image_url:"https://static.wikia.nocookie.net/tekken/images/c/cc/Tekken8_icon.jpg/revision/latest?cb=20230103023409&path-prefix=en",
        release_date:"January 26, 2024",
    },
    GameData{
        title:"Tekken Tag Tournament",
        keywords:&["ttt"],
        description:"Tekken Tag Tournament (鉄拳タッグトーナメント Tekken Taggu Tōnamento?, lit. Iron Fist Tag Tournament) is the fourth installment in the Tekken fighting game series and a spin-off of the main series, focusing on tag team battles. It is not canonical to the Tekken storyline. The game was originally available as an update kit for Tekken 3, running on the same System 12 arcade board. Tekken Tag Tournament was first released on arcades in 1999. It was ported to the PlayStation 2 home console in 2000 (released as a launch title outside Japan), though the PS2 version ran on an enhanced game engine with better graphics, which allowed the characters and stages to appear less angular and more detailed compared to how they used to look in the PS1 Tekken trilogy. The game combines most characters found in both Tekken 3 and Tekken 2. The game received a sequel 12 years later, Tekken Tag Tournament 2, as well as a remastered for PlayStation 3 version entitled Tekken Tag Tournament HD.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/a/a1/Tekkentag.jpg/revision/latest?cb=20161122162734&path-prefix=en",
        release_date:"July 1999",
    },
    GameData{
        title:"Tekken Tag Tournament 2",
        keywords:&["ttt2"],
        description:"Tekken Tag Tournament 2 (鉄拳タッグトーナメント2 Tekken Taggu Tōnamento?, lit. Iron Fist Tag Tournament 2) is a 3D fighting game in the Tekken series and the successor to 1999's Tekken Tag Tournament. The game was released in Japanese arcades on September 14, 2011, with a playable demo for the PlayStation 3 included with the Tekken Hybrid collection, released in North America and Europe in November 2011. An update for the arcade version, Tekken Tag Tournament 2 Unlimited, was released on March 27, 2012 in Japan. A home version based on the update was released on September 11, 2012 for the PlayStation 3 and Xbox 360. It was also ported to the Wii U as one of the system's launch titles in November 2012, subtitled Wii U Edition and featuring bonus exclusive content. Like its predecessor, Tekken Tag Tournament 2 focuses on tag team battles. As an expansive non-canonical game, it has a large roster of 61 characters, more than any other title in the Tekken series. While originally intended to only feature current characters from the canon Tekken 6, the revival of Jun Kazama as a playable character (who last appeared in 1995's Tekken 2) after many fan requests to Harada led to a wave of other revivals from older titles, many of whom were released as DLCs, turning the game into an 'all-stars' Tekken title.",
        image_url:"https://static.wikia.nocookie.net/tekken/images/3/31/TTT2_PS3_Cover.jpg/revision/latest?cb=20210806004948&path-prefix=en",
        release_date:"September 14, 2011",
    },
];

pub fn get_game(query: &str) -> Option<&'static GameData<'static>> {
    let query_lower = query.to_lowercase();
    let exact_match = GAMES.iter().find(|game| {
        game.title.to_lowercase().contains(&query_lower)
            || game.keywords.contains(&query_lower.as_str())
    });
    if let Some(game) = exact_match {
        return Some(game);
    }
    GAMES
        .iter()
        .find(|game| game.description.to_lowercase().contains(&query_lower))
}
